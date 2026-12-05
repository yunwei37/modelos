// SPDX-License-Identifier: MIT
//! Original native MMVQ argument and storage layouts. Kernel selection reads
//! the Image's original-library result, never an architecture tuning table.
use modelos_core::gpu::program::{Launch, Recipe};
use super::PromptNativeMmvq;
use modelos_core::gpu::{Error, Result};

pub const QUANTIZE_KEY: u32 = 106;
pub const INTERLEAVE_KEY: u32 = 107;

/// native_q8_1_bytes: no padding between activation columns.
pub fn q8_bytes(elements: u32) -> u64 {
    u64::from(elements / 32) * 36
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Interleave {
    pub input: u64,
    pub block_major: u64,
    pub position_major: u64,
    pub scales: u64,
    pub blocks: u32,
    pub elements: u32,
    pub columns_padded: u32,
}
impl Interleave {
    pub fn parameters(&self) -> Launch<44> {
        Recipe::arguments::<44>([
            (8, self.input), (8, self.block_major), (8, self.position_major), (8, self.scales),
            (4, (self.blocks) as u64), (4, (self.elements) as u64), (4, (self.columns_padded) as u64),
        ])
    }
}
impl Interleave {
    /// Original q8_1_il_parts: two int32 planes, then FP32 block scales.
    pub fn new(input: u64, output: u64, inputs: u32, columns: u32) -> Self {
        let cp = match columns {
            2 => 2,
            3 | 4 => 4,
            _ => 8,
        };
        let blocks = inputs / 32;
        let plane = u64::from(blocks) * u64::from(cp) * 8 * 4;
        Self {
            input,
            block_major: output,
            position_major: output + plane,
            scales: output + plane * 2,
            blocks,
            elements: blocks * 8 * columns,
            columns_padded: cp,
        }
    }
    pub fn bytes(&self) -> u64 {
        u64::from(self.blocks) * u64::from(self.columns_padded) * 68
    }
}

/// Common GGUF weight / plain Q8_1 activation / output pointer contract.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Dot {
    pub weights: u64,
    pub input: u64,
    pub output: u64,
    pub inputs: u32,
    pub outputs: u32,
}

impl PromptNativeMmvq {
    pub fn parameters(&self, dot: Dot, interleave: Option<&Interleave>) -> Result<Launch<48>> {
        if self.layout >= 2 {
            let (input, scales) = if self.columns == 1 {
                (dot.input, 0)
            } else {
                let i = interleave.ok_or(Error::Missing)?;
                (
                    if self.layout == 3 {
                        i.position_major
                    } else {
                        i.block_major
                    },
                    i.scales,
                )
            };
            Ok(Recipe::arguments([(8, dot.weights), (8, input), (8, scales), (8, dot.output),
                (4, u64::from(dot.inputs)), (4, u64::from(dot.outputs))]))
        } else {
            Ok(Recipe::arguments([(8, dot.weights), (8, dot.input), (8, dot.output),
                (4, u64::from(dot.inputs)), (4, u64::from(dot.outputs))].into_iter()
                .chain((self.layout == 1).then_some([(8, 0), (8, 0)]).into_iter().flatten())))
        }
    }
}

#[cfg(test)]
#[path = "native_mtp_projection_tests.rs"]
mod mtp_tests;
#[cfg(test)]
#[path = "native_mmvq_tests.rs"]
mod tests;
