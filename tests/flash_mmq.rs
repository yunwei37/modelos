// SPDX-License-Identifier: MIT
//! Original GGML metadata ABI, independently evaluated on the CPU.
use modelos_core::gpu::Error;
use modelos_models::flash::mmq::q8_bytes;
#[test]
fn original_q8_pitch_and_tail_are_charged_without_truncation() {
    assert_eq!(q8_bytes(80, 2560), Ok(248832));
    assert_eq!(q8_bytes(80, 640), Ok(110592));
    assert_eq!(q8_bytes(0, 640), Err(Error::Invalid));
    assert_eq!(q8_bytes(u32::MAX, u32::MAX), Err(Error::Bounds));
}
