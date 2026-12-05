// SPDX-License-Identifier: MIT
//! Native PLE buffer roles for the Image launch recipe.
//! Source I/O, residual writes, history snapshots and Commit remain with the owner.

#[cfg(test)]
#[path = "native_ple_mapped_tests.rs"]
mod mapped_tests;
#[cfg(test)]
#[path = "native_ple_tests.rs"]
mod tests;

/// PLE between the layer-0 boundary write and layer-1 attention. Snapshots
/// remain live through state Commit.
pub mod decode_ple_buffer {
    pub const INPUT: u32 = 0;
    pub const KEY: u32 = 1;
    pub const VALUE: u32 = 2;
    pub const KEY_NORM: u32 = 3;
    pub const NORMALIZED: u32 = 4;
    pub const GATE: u32 = 5;
    pub const GATED: u32 = 6;
    pub const CONV: u32 = 7;
    pub const SNAPSHOTS: u32 = 8;
}
