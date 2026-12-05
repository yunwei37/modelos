// SPDX-License-Identifier: MIT
//! Original accepted-prefix Commit argument layouts for retained native windows.
//! The vocabulary lowers selected-bank launches; these layouts publish no state version.
use modelos_core::gpu::program::{Launch, Recipe};
/// Original RopeTab, separate from the mRoPE position-table operand.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RopeTable {
    pub cos: u64,
    pub sin: u64,
    pub max_pos: u32,
}

/// The original process scaling, carried as its exact FP32 argument bits.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Scaling {
    pub theta: u32,
    pub frequency: u32,
    pub corr_low: u32,
    pub corr_high: u32,
    pub extrapolation: u32,
    pub magnitude: u32,
}

pub const CONV_KEY: u32 = 280;
pub const STEP_KEY: u32 = 281;
pub const COPY_KEY: u32 = 282;
pub const CONV_BYTES: usize = 48;
pub const STEP_BYTES: usize = 80;
pub const INDEX_BYTES: usize = 872;
pub const COPY_BYTES: usize = 40;
pub const MAX_INDEX_LAYERS: usize = 16;

pub fn index_key(table: bool) -> u32 {
    283 + u32::from(table)
}
/// Original QsaIndexerLayers, including every supplied snapshot source.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct IndexLayers {
    pub gamma: [u64; MAX_INDEX_LAYERS],
    pub tail_source: [u64; MAX_INDEX_LAYERS],
    pub tail: [u64; MAX_INDEX_LAYERS],
    pub dead: [u64; MAX_INDEX_LAYERS],
    pub pooled: [u64; MAX_INDEX_LAYERS],
    pub block_positions: [u64; MAX_INDEX_LAYERS],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct IndexAppendLayers {
    pub input: u64,
    pub input_stride: u64,
    pub positions: u64,
    pub position_stride: u32,
    pub steps: u32,
    pub first: u32,
    pub epsilon: u32,
    pub layers: IndexLayers,
    pub max_cells: u32,
    pub scaling: Scaling,
    pub mrope: u64,
    pub table: RopeTable,
}
impl IndexAppendLayers {
    pub fn parameters(&self) -> Launch<INDEX_BYTES> {
        Recipe::arguments([
            (8, self.input), (8, self.input_stride), (8, self.positions),
            (4, (self.position_stride) as u64), (4, (self.steps) as u64), (4, (self.first) as u64),
            (4, (self.epsilon) as u64),
        ].into_iter()
            .chain([&self.layers.gamma, &self.layers.tail_source, &self.layers.tail, &self.layers.dead,
                &self.layers.pooled, &self.layers.block_positions].into_iter().flatten().map(|&v| (8, v)))
            .chain([
            (4, (self.max_cells) as u64), (4, (self.scaling.theta) as u64), (4, (self.scaling.frequency) as u64),
            (4, (self.scaling.corr_low) as u64), (4, (self.scaling.corr_high) as u64), (4, (self.scaling.extrapolation) as u64),
            (4, (self.scaling.magnitude) as u64), (8, self.mrope), (8, self.table.cos),
            (8, self.table.sin), (4, (self.table.max_pos) as u64), (4, (0) as u64),
        ]))
    }
}
/// The original indexed copy selects a retained PLE history with keep - 1.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CopyIndexed {
    pub output: u64,
    pub input: u64,
    pub stride: u64,
    pub index: u64,
    pub elements: u64,
}
impl CopyIndexed {
    pub fn parameters(&self) -> Launch<COPY_BYTES> {
        Recipe::arguments::<COPY_BYTES>([
            (8, self.output), (8, self.input), (8, self.stride), (8, self.index), (8, self.elements),
        ])
    }
}

#[cfg(test)]
#[path = "native_commit_tests.rs"]
mod tests;
