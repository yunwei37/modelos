// SPDX-License-Identifier: MIT
//! Original ggml Expert MMQ/quantize ABI, selected from this Image's table.
//! No GPU implementation, placement policy, allocator, upload or host wait.
use super::{program::Command, Model};
use modelos_core::memory::state::transfer::MappedRange;
use modelos_core::gpu;
type Result<T> = gpu::Result<T>;
#[cfg(test)]
#[path = "mmq_tests.rs"]
mod tests;
pub fn q8_bytes(rows: u32, cols: u32) -> Result<u64> {
    if rows == 0 { return Err(gpu::Error::Invalid); }
    u64::from(rows)
        .checked_mul(u64::from(cols).div_ceil(512) * 4 * 144)
        .and_then(|n| n.checked_add(128 * 144))
        .ok_or(gpu::Error::Bounds)
}
#[derive(Clone, Copy)]
pub struct ProductBuffers<'a> {
    pub weights: MappedRange<'a>,
    pub quantized: MappedRange<'a>,
    pub bounds: MappedRange<'a>,
    pub identity: MappedRange<'a>,
    pub output: MappedRange<'a>,
    pub fixup: Option<MappedRange<'a>>,
}
/// A dense projection uses the same original MMQ ABI as one Expert, with
/// contiguous identity rows and one bounds interval. E-9's hidden branch
/// has `rows * hc` rows, independently of the main prompt's row count.
pub struct Dense<'a> {
    pub kind: u32,
    pub rows: u32,
    pub columns: u32,
    pub depth: u32,
    pub units: u32,
    pub buffers: ProductBuffers<'a>,
}

impl<'image> Model<'image> {
    /// Lower E-9's Q8_0 matrices through the registered MMQ kernels. The
    /// caller produces identity/bounds and quantizes its FP32 branch first.
    pub(super) fn dense_calls(
        &self,
        registry: crate::flash::program::Registry<'_>,
        p: &Dense<'_>,
        sink: &mut dyn FnMut(Command<'_>) -> Result<()>,
    ) -> Result<()> {
        let weights = self.prompt().weights();
        let block = (0..weights.blocks())
            .map(|i| weights.block(i))
            .find(|b| b.kind == p.kind)
            .ok_or(gpu::Error::Unsupported)?;
        self.recipe.stage(b"mmq", p.units, |name| Ok(i64::from(match name {
            b"rows" => p.rows, b"kind" => p.kind, b"columns" => p.columns,
            b"depth" => p.depth, b"elements" => block.elements, b"bytes" => block.bytes,
            b"units" => p.units, _ => return Err(gpu::Error::Missing),
        })), &[p.buffers.weights.address(), p.buffers.quantized.address(),
            p.buffers.identity.address(), p.buffers.bounds.address(), p.buffers.output.address(),
            p.buffers.fixup.map_or(0, |f| f.address()), 0], (&|_| (0, 0), &[]), &mut |step, _| {
            let gpu::program::Step::Kernel { role, parameters, grid, block, shared } = step
                else { return Err(gpu::Error::Invalid) };
            let index = u32::from_le_bytes(role[..4].try_into().unwrap());
            sink(Command::Kernel { role: (self.entry(registry, index)?, None, &[], &[]),
                parameters, grid, block, shared })
        })
    }
}
