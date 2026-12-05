// SPDX-License-Identifier: MIT
//! Scratch offsets for the original resident MTP expert kernels.
use super::*;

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
