// SPDX-License-Identifier: MIT
//! Indexed copy arguments for retained native PLE history.
use modelos_core::gpu::program::{Launch, Recipe};
pub const COPY_KEY: u32 = 282;
pub const COPY_BYTES: usize = 40;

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
