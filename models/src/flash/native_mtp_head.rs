// SPDX-License-Identifier: MIT
//! Original MTP head postprocessing. Probabilities are computed before
//! subset IDs become token IDs; selection carries the raw HC residual.

#[cfg(test)]
#[path = "native_mtp_head_tests.rs"]
mod tests;
