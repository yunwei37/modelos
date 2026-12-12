// SPDX-License-Identifier: MIT
//! Original variable-length GDN tables over the sole owner's retained rows.
//! This is staging, not Request admission, a state lease or Version publication.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub tokens: u32,
    pub sequences: u32,
    pub chunks: u32,
    pub maximum: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Request {
    pub slot: u32,
    pub tokens: u32,
    pub has_initial: bool,
}
pub struct Tables<'a> {
    pub has_initial: &'a mut [u8],
    pub chunk_indices: &'a mut [i32],
    pub chunk_offsets: &'a mut [i64],
}
#[derive(Clone, Copy)]
pub struct Plan {
    pub(super) requests: [Request; 16],
    chunk: u32,
    shape: Shape,
}
impl Plan {
    pub fn new(requests: impl IntoIterator<Item = impl core::borrow::Borrow<Request>>, chunk: u32) -> Self {
        let mut retained = [Request::default(); 16];
        let mut shape = Shape { tokens: 0, sequences: 0, chunks: 0, maximum: 0 };
        for request in requests {
            let r = *request.borrow();
            retained[shape.sequences as usize] = r;
            shape.tokens += r.tokens;
            shape.sequences += 1;
            shape.chunks += r.tokens.div_ceil(chunk);
            shape.maximum = shape.maximum.max(r.tokens);
        }
        Self { requests: retained, chunk, shape }
    }
    pub fn shape(&self) -> Shape {
        self.shape
    }
    pub fn chunk(&self) -> u32 {
        self.chunk
    }
    /// CPU tables stay unpublished until their owner's metadata copy and consuming Step fence.
    pub fn write(&self, t: Tables<'_>) {
        let b = self.shape.sequences as usize;
        t.chunk_offsets[0] = 0;
        let mut chunk = 0usize;
        for (i, r) in self.requests[..b].iter().enumerate() {
            t.has_initial[i] = u8::from(r.has_initial);
            for j in 0..r.tokens.div_ceil(self.chunk) {
                t.chunk_indices[chunk * 2] = i as i32;
                t.chunk_indices[chunk * 2 + 1] = j as i32;
                chunk += 1;
            }
            t.chunk_offsets[i + 1] = chunk as i64;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn requests() -> [Request; 3] {
        [
            Request { slot: 5, tokens: 70, has_initial: true },
            Request { slot: 2, tokens: 64, has_initial: false },
            Request { slot: 9, tokens: 1, has_initial: true },
        ]
    }
    #[test]
    fn shape_counts_tokens_chunks_and_the_longest_request() {
        let plan = Plan::new(&requests(), 64);
        let s = plan.shape();
        assert_eq!((s.tokens, s.sequences, s.chunks, s.maximum), (135, 3, 4, 70));
        assert_eq!(plan.chunk(), 64);
    }
    #[test]
    fn tables_hold_initial_flags_prefix_sums_and_per_chunk_pairs() {
        let plan = Plan::new(&requests(), 64);
        let mut has_initial = [0u8; 3];
        let mut chunk_indices = [0i32; 8];
        let mut chunk_offsets = [0i64; 4];
        plan.write(Tables {
            has_initial: &mut has_initial,
            chunk_indices: &mut chunk_indices,
            chunk_offsets: &mut chunk_offsets,
        });
        assert_eq!(has_initial, [1, 0, 1]);
        assert_eq!(chunk_indices, [0, 0, 0, 1, 1, 0, 2, 0]);
        assert_eq!(chunk_offsets, [0, 2, 3, 4]);
    }
}
