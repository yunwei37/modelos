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
    fn region(
        &self,
        layout: &CheckpointLayout,
        index: usize,
        offset: u64,
        ranks: &mut [u32; 2],
    ) -> Result<Region> {
        let schema = self.schema;
        let geometry = self.geometry;
        let first = self.reservation.slot(0);
        let slot = geometry.canonical_slot(self.reservation.handle().slot);
        let layers = schema.facts().layers;
        let main = layers as usize * 2;
        if index >= main {
            let head = if layout.version.position > 1 {
                index - main
            } else {
                2
            };
            let bytes = (layout.version.position - 1) * geometry.kv_row_bytes();
            let (range, size, skip, role) = match head {
                0 | 1 => {
                    let (k, v) = geometry.mtp_kv(self.range);
                    (
                        if head == 0 { k } else { v },
                        bytes,
                        first as u64 * geometry.kv_row_bytes(),
                        4 + head as u32,
                    )
                }
                2 => (
                    geometry.mtp_hidden(self.range, self.reservation.handle().slot, 0),
                    geometry.hidden_row_bytes(),
                    0,
                    6,
                ),
                _ => return Err(Error::Invalid),
            };
            return Ok(Region {
                address: range.address() + skip,
                bytes: size,
                offset,
                mirror: 0,
                role,
                layer: layers,
            });
        }
        let layer = (index / 2) as u32;
        let part = index % 2;
        let kind = schema.layer(layer);
        let pair = match kind {
            Layer::GatedDelta => geometry.cell_bytes(),
            Layer::Attention => [layout.version.position * geometry.kv_row_bytes(); 2],
        };
        let (banks, skip, role) = match kind {
            Layer::GatedDelta => {
                let (a, b) = geometry.gdn(ranks[0], self.range);
                ranks[0] += part as u32;
                ([a, b], slot as u64 * pair[part], part as u32)
            }
            Layer::Attention => {
                let (a, b) = geometry.kv(ranks[1], self.range);
                ranks[1] += part as u32;
                (
                    [a, b],
                    first as u64 * geometry.kv_row_bytes(),
                    part as u32 + 2,
                )
            }
        };
        Ok(Region {
            address: banks[part].address() + skip,
            bytes: pair[part],
            offset,
            mirror: 0,
            role,
            layer,
        })
    }
    /// Short output buffers leave the Regions untouched.
    pub fn project(&self, layout: CheckpointLayout, regions: &mut [Region]) -> Result<()> {
        let count = layout.space.region_capacity as usize;
        if regions.len() < count {
            return Err(Error::Capacity);
        }
        let (mut offset, mut ranks) = (0, [0, 0]);
        for (i, target) in regions[..count].iter_mut().enumerate() {
            *target = self.region(&layout, i, offset, &mut ranks)?;
            offset += target.bytes;
        }
        Ok(())
    }
}
