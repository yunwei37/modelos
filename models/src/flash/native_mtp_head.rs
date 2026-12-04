// SPDX-License-Identifier: MIT
//! Original MTP head postprocessing. Probabilities are computed before
//! subset IDs become token IDs; selection carries the raw HC residual.
pub const PROBABILITY_KEY: u32 = 298;
pub const MAP_KEY: u32 = 299;
pub const SELECT_KEY: u32 = 300;

// verify_kernels.cu::TopRow. The original arena is zeroed before its first
// reader. Its kernel resets counter after every completed row.
#[repr(C)]
struct TopRow {
    counter: u32,
    pad: [u32; 3],
    parts: [f32; 32],
}
pub const TOP_ROW_BYTES: u64 = core::mem::size_of::<TopRow>() as u64;

#[cfg(test)]
#[path = "native_mtp_head_tests.rs"]
mod tests;
