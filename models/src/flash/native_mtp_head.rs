// SPDX-License-Identifier: MIT
//! Original MTP head postprocessing. Probabilities are computed before
//! subset IDs become token IDs; selection carries the raw HC residual.
pub const PROBABILITY_KEY: u32 = 298;
pub const MAP_KEY: u32 = 299;
pub const SELECT_KEY: u32 = 300;

#[cfg(test)]
#[path = "native_mtp_head_tests.rs"]
mod tests;
