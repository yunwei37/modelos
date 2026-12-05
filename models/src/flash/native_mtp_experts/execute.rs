// SPDX-License-Identifier: MIT
//! Borrowed resident MTP operands, lowered by the common recorder.
use super::*;
use crate::flash::{
    native_moe::GroupTables,
    program::Command,
    Model,
};
use modelos_core::{
    gpu::{page_tables::Mapping, Result},
    memory::state::transfer::MappedRange,
};

/// Original moe_grouped_s2 scratch offsets. Gate/up is first, followed by
/// 16-byte-padded Q8_0 blocks and then the intermediate's FP32 scale plane.
#[derive(Clone, Copy)]
pub struct ScratchLayout {
    pub hits: u32,
    pub hidden_offset: u64,
    pub scales_offset: u64,
    pub bytes: u64,
}
impl ScratchLayout {
    pub fn new(rows: u32) -> Self {
        // The selected grouped shape stages at most GMAX=8 tokens for one Expert.
        let hits = rows * 10;
        let hidden_offset = (u64::from(hits) * 2 * u64::from(FF) * 4).next_multiple_of(16);
        let scales_offset = hidden_offset + (u64::from(hits) * u64::from(FF / 32) * 34).next_multiple_of(16);
        Self {
            hits,
            hidden_offset,
            scales_offset,
            bytes: scales_offset + u64::from(hits) * u64::from(FF / 32) * 4,
        }
    }
}

/// The original GPU router supplies ten valid, distinct IDs per token in
/// 0..512. Its publication precedes this sequence, and every mapping stays
/// retained through the Step. Tables are outputs here; `counts` has TWO
/// int32 slots (number of groups, total hits). No host table is inferred.
#[derive(Clone, Copy)]
pub struct Buffers<'a> {
    pub rows: u32,
    pub mixed: MappedRange<'a>,
    pub ids: MappedRange<'a>,
    pub tables: GroupTables<'a>,
    pub input_blocks: MappedRange<'a>,
    pub input_scales: MappedRange<'a>,
    pub scratch: MappedRange<'a>,
    pub parts: MappedRange<'a>,
}

impl<'image> Model<'image> {
    pub(in crate::flash) fn native_mtp_experts_calls(
        &self,
        registry: crate::flash::program::Registry<'_>,
        p: &Buffers<'_>,
        operands: &[&Mapping],
        sink: &mut dyn FnMut(Command<'_>) -> Result<()>,
    ) -> Result<()> {
        let layout = ScratchLayout::new(p.rows);
        let w = self.prompt().weights().global(4 + 3 + crate::flash::mtp::tensor::COUNT)?;
        let pool = modelos_core::image::retained_range(operands, w.data, u64::from(w.ne0))?;
        let hits = u64::from(layout.hits);
        let blocks = u64::from(p.rows) * u64::from(EMBEDDING / 32);
        let mixed = p.mixed.head(u64::from(p.rows) * u64::from(EMBEDDING) * 4);
        let ids = p.ids.head(hits * 4);
        let t = GroupTables {
            pointers: p.tables.pointers.head(hits * 8),
            starts: p.tables.starts.head((hits + 1) * 4),
            counts: p.tables.counts.head(8),
            tokens: p.tables.tokens.head(hits * 4),
            destinations: p.tables.destinations.head(hits * 4),
        };
        let input = p.input_blocks.head(blocks * 34);
        let scales = p.input_scales.head(blocks * 4);
        let scratch = p.scratch.head(layout.bytes);
        let parts = p.parts.head(hits * u64::from(EMBEDDING) * 4);
        self.recipe.stage(b"native_mtp_experts", 0, |_| Ok(i64::from(p.rows)), &[
            ids.address(), pool.address(), t.pointers.address(), t.starts.address(), t.counts.address(),
            t.destinations.address(), t.tokens.address(), mixed.address(), input.address(), scales.address(),
            scratch.address(), parts.address(),
        ], (&|_| (0, 0), &[]), &mut |step, _| {
            let modelos_core::gpu::program::Step::Kernel { role, parameters, grid, block, shared } = step else { return Err(modelos_core::gpu::Error::Invalid) };
            sink(Command::Kernel { role: (registry.role(role)?, None, &[], &[]), parameters, grid, block, shared })
        })
    }
}
