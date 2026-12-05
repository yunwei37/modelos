// SPDX-License-Identifier: MIT
//! MTP's original resident CPU-planar S2 expert ABI. Activations have
//! Q8_0 blocks AND a separate FP32 scale plane. No native GGUF/Q8_1 Expert
//! entry can substitute for these original kernels.
mod execute;
pub use execute::{Buffers, ScratchLayout};

// Compiled geometry in the unchanged cpu/expert.hpp and grouped kernels.
pub const EMBEDDING: u32 = 2560;
pub const FF: u32 = 640;

#[cfg(test)]
#[path = "native_mtp_experts_lowering_tests.rs"]
mod lowering_tests;
