// SPDX-License-Identifier: MIT
//! Published position rows for Flash QSA recording.
//! Live page maps stay on the device in the selected bank.
use modelos_core::memory::state::transfer::MappedRange;
/// CPU-owned metadata after its exact upload/coherent publication. This is
/// unrelated to the Image's INITIAL page maps and retains no live-map copy.
#[derive(Clone, Copy)]
pub struct PositionRows<'a> {
    words: &'a [i32],
    pub(super) mapped: MappedRange<'a>,
}
impl<'a> PositionRows<'a> {
    /// The published words, which a Program retains with it.
    pub(super) fn words(&self) -> &'a [i32] {
        self.words
    }
    /// Reusable prompt grid bound, including every query's final pooled block.
    pub(super) fn score_reach(&self) -> u32 {
        (self.words.chunks_exact(4).map(|row| row[2] as u32).max().unwrap() + 1).next_power_of_two()
    }
    /// # Safety
    /// The owner has published exactly these words at mapped, retains its backing
    /// and excludes all writers through the same submitted Step's drainage.
    pub unsafe fn after_upload(words: &'a [i32], mapped: MappedRange<'a>) -> Self {
        Self { words, mapped }
    }
    /// Original four integers per query.
    pub(super) fn write_iter(
        out: &mut [i32],
        positions: impl ExactSizeIterator<Item = u32>,
        top_k: u32,
        block: u32,
    ) {
        let cap = top_k + block - 1;
        for (word, pos) in out.chunks_exact_mut(4).zip(positions) {
            word.copy_from_slice(&[
                pos as i32,
                (pos + 1) as i32,
                ((pos + 1) / block) as i32,
                (pos + 1).min(cap) as i32,
            ]);
        }
    }
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    fn rows(positions: &[u32], top_k: u32, block: u32) -> std::vec::Vec<i32> {
        let mut out = std::vec![0; positions.len() * 4];
        PositionRows::write_iter(&mut out, positions.iter().copied(), top_k, block);
        out
    }
    #[test]
    fn each_query_gets_position_next_position_block_index_and_capped_span() {
        // top_k 8, block 4: cap = 8 + 3 = 11.
        let out = rows(&[0, 3, 40], 8, 4);
        assert_eq!(out, [0, 1, 0, 1, 3, 4, 1, 4, 40, 41, 10, 11]);
    }
}
