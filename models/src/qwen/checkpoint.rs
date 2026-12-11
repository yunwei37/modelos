// SPDX-License-Identifier: MIT
//! Hybrid state projection. The owner retains reservations and mappings
//! through the copy fence; dense KV borrows its committed Memory ranges.
use crate::qwen3_5::{
    image::{Layer, Schema},
    state,
};
use modelos_core::memory::state::transfer::MappedRange;
use modelos_core::{
    memory::{KvReservation, Region, SchemaWorkspace},
    model::{CheckpointLayout, StateCopy},
    Error, Result,
};
pub struct Checkpoint<'a, 'image> {
    range: MappedRange<'a>,
    reservation: &'a KvReservation,
    schema: &'a Schema<'image>,
    geometry: state::Layout,
}
impl<'a, 'image> Checkpoint<'a, 'image> {
    pub fn hybrid(
        schema: &'a Schema<'image>,
        geometry: state::Layout,
        range: MappedRange<'a>,
        reservation: &'a KvReservation,
    ) -> Self {
        Self {
            range,
            reservation,
            schema,
            geometry,
        }
    }
    pub fn layout(&self, copy: StateCopy) -> Result<Option<CheckpointLayout>> {
        let reservation = self.reservation;
        let current = reservation.version();
        if let StateCopy::SavePrefix(n) = copy {
            if n != 0 && u64::from(n) < current.position {
                return Ok(None);
            }
        }
        let version = match copy {
            StateCopy::Restore(saved) => saved,
            _ => current,
        };
        let tokens = u32::try_from(version.position).map_err(|_| Error::Capacity)?;

        let schema = self.schema;
        let geometry = self.geometry;
        let layers = schema.facts().layers;
        let mtp = geometry.has_mtp();
        // MTP always keeps its hidden row, plus K/V after the first input.
        let regions = layers * 2 + if mtp { 1 + 2 * u32::from(tokens > 1) } else { 0 };
        let [conv, recurrent] = geometry.cell_bytes();
        let [gdn, attention] = geometry.layer_counts();
        let mut payload = (conv + recurrent) * gdn as u64
            + geometry.kv_row_bytes() * tokens as u64 * attention as u64 * 2;
        if mtp {
            payload +=
                (tokens as u64 - 1) * geometry.kv_row_bytes() * 2 + geometry.hidden_row_bytes();
        }
        Ok(Some(CheckpointLayout {
            version,
            space: SchemaWorkspace {
                region_capacity: regions,
                payload_bytes: payload,
            },
        }))
    }
    /// Project the retained Version in one pass, reusing its physical row bases.
    /// Short output buffers leave every Region untouched.
    pub fn project(&self, layout: CheckpointLayout, regions: &mut [Region]) -> Result<()> {
        let count = layout.space.region_capacity as usize;
        if regions.len() < count { return Err(Error::Capacity); }
        let geometry = self.geometry;
        let layers = self.schema.facts().layers;
        let main = layers as usize * 2;
        let first = u64::from(self.reservation.slot(0)) * geometry.kv_row_bytes();
        let slot = geometry.canonical_slot(self.reservation.handle().slot);
        let (mut offset, mut ranks) = (0, [0, 0]);
        for (index, target) in regions[..count].iter_mut().enumerate() {
            let (range, bytes, skip, role, layer) = if index >= main {
                let head = if layout.version.position > 1 { index - main } else { 2 };
                let (range, bytes, skip) = if head < 2 {
                    let (k, v) = geometry.mtp_kv(self.range);
                    (if head == 0 { k } else { v },
                        (layout.version.position - 1) * geometry.kv_row_bytes(), first)
                } else {
                    (geometry.mtp_hidden(self.range, self.reservation.handle().slot, 0),
                        geometry.hidden_row_bytes(), 0)
                };
                (range, bytes, skip, 4 + head as u32, layers)
            } else {
                let layer = (index / 2) as u32;
                let part = index % 2;
                let (banks, bytes, skip, role) = match self.schema.layer(layer) {
                    Layer::GatedDelta => {
                        let banks = geometry.gdn(ranks[0], self.range);
                        ranks[0] += part as u32;
                        let bytes = geometry.cell_bytes()[part];
                        (banks, bytes, u64::from(slot) * bytes, part as u32)
                    }
                    Layer::Attention => {
                        let banks = geometry.kv(ranks[1], self.range);
                        ranks[1] += part as u32;
                        (banks, layout.version.position * geometry.kv_row_bytes(), first, part as u32 + 2)
                    }
                };
                (if part == 0 { banks.0 } else { banks.1 }, bytes, skip, role, layer)
            };
            *target = Region { address: range.address() + skip, bytes, offset, mirror: 0, role, layer };
            offset += bytes;
        }
        Ok(())
    }
}
