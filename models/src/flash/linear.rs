// SPDX-License-Identifier: MIT
//! Original Flash CUTLASS BF16/F16 projection and GGUF dequant launch data.
//! No GPU implementation, allocation, upload, host wait, policy or Commit.
use super::{program::Command, Model};
use modelos_core::gpu;
use modelos_core::memory::state::transfer::MappedRange;
type Result<T> = gpu::Result<T>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightId {
    Layer { layer: u32, role: u32 },
    Global { role: u32 },
}
/// BF16 optionally retains the low half; quantized weights use the original
/// format dequantizer and a caller-owned complete FP16 scratch matrix.
pub enum Input<'a> {
    Bf16 {
        high: MappedRange<'a>,
        low: Option<MappedRange<'a>>,
    },
    QuantizedF16 {
        input: MappedRange<'a>,
        scratch: MappedRange<'a>,
    },
}
pub struct Projection<'a> {
    pub weight: WeightId,
    pub rows: u32,
    pub input_stride: u32,
    pub output_stride: u32,
    pub input: Input<'a>,
    pub output: MappedRange<'a>,
}
impl<'image> Model<'image> {
    /// Encode and emit into the SAME open recorder. Composite architecture
    /// stages reuse this, without temporary Programs or separate submissions.
    pub(super) fn projection_calls(
        &self,
        registry: crate::flash::program::Registry<'_>,
        p: &Projection<'_>,
        sink: &mut dyn FnMut(Command<'_>) -> Result<()>,
    ) -> Result<()> {
        let weights = self.prompt().weights();
        let w = match p.weight {
            WeightId::Layer { layer, role } => weights.tensor(layer, role),
            WeightId::Global { role } => weights.global(role),
        }
        .map_err(|_| gpu::Error::Invalid)?;
        let n = w.ne1.max(1);
        let k = w.ne0;

        let narrow = n % 128 != 0;
        let entry = self.recipe.entry(if narrow { b"matrix_narrow" } else { b"matrix_wide" })?;
        let matrix = |input, weight, accumulate| self.recipe.launch_frame::<360>(entry,
            &[i64::from(p.rows), i64::from(n), i64::from(k),
              i64::from(p.input_stride), i64::from(p.output_stride), accumulate],
            &[input, weight, p.output.address()]);
        let index = if narrow { 46 } else { 44 };
        match p.input {
            Input::Bf16 { high, low } => {
                for (input, accumulate) in [(Some(high), 0), (low, 1)] {
                    if let Some(input) = input {
                        let launch = matrix(input.address(), w.data, accumulate)?;
                        sink(Command::Kernel { role: (self.entry(registry, index)?, None, &[], &[]), parameters: launch.bytes(), grid: launch.grid, block: launch.block, shared: launch.shared })?;
                    }
                }
                Ok(())
            }
            Input::QuantizedF16 { input, scratch } => {
                let block = (0..weights.blocks())
                    .map(|i| weights.block(i))
                    .find(|b| b.kind == w.kind)
                    .ok_or(gpu::Error::Unsupported)?;
                let stride = u64::from(k / block.elements) * u64::from(block.bytes);

                let dequant = match w.kind {
                    8 => 60,
                    12 => 58,
                    13 => 59,
                    14 => 61,
                    20 => 63,
                    23 => 62,
                    _ => return Err(gpu::Error::Unsupported),
                };
                let mut args = [0u8; 56];
                for (i, v) in [
                    w.native,
                    stride,
                    0,
                    u64::from(n),
                    u64::from(k / 32),
                    u64::from(k),
                    scratch.address(),
                ]
                .into_iter()
                .enumerate()
                {
                    args[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
                }
                let groups = u64::from(n) * u64::from(k / 32);
                let grid = groups.div_ceil(256) as u32;
                let gemm = matrix(input.address(), scratch.address(), 0)?;
                {
                    sink(Command::Kernel { role: (self.entry(registry, dequant)?, None, &[], &[]), parameters: &args, grid: [grid, 1, 1], block: [256, 1, 1], shared: 0 })?;
                    sink(Command::Kernel { role: (self.entry(registry, index + 1)?, None, &[], &[]), parameters: gemm.bytes(), grid: gemm.grid, block: gemm.block, shared: gemm.shared })
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::flash::runtime::tests as runtime;
    #[test]
    fn library_index_follows_precision_and_column_width() {
        std::thread::Builder::new().stack_size(32 << 20).spawn(|| {
            let data = runtime::physical_parts().unwrap();
            let model = Model::parse(&data).unwrap();
            let (_owner, maps) = runtime::mapped_aliases([(0xf000000000, 1 << 20)]);
            let view = MappedRange::new(&maps[0], 0, maps[0].bytes());
            runtime::with_entries(&model, |registry| {
                let mut seen = [false; 3];
                for layer in [0, 1] {
                    for role in 0..37 {
                        let Ok(w) = model.prompt().weights().tensor(layer, role) else { continue };
                        let bf16 = w.kind == 30;
                        let dequant = match w.kind { 8 => 60, 12 => 58, 13 => 59, 14 => 61, 20 => 63, 23 => 62, _ if bf16 => 0, _ => continue };
                        let expected = if w.ne1.max(1) % 128 == 0 { 44 } else { 46 } + u32::from(!bf16);
                        let projection = Projection { weight: WeightId::Layer { layer, role }, rows: 129,
                            input_stride: w.ne0 + 8, output_stride: w.ne1.max(1) + 8, output: view,
                            input: if bf16 { Input::Bf16 { high: view, low: Some(view) } }
                                else { Input::QuantizedF16 { input: view, scratch: view } } };
                        let mut calls = 0;
                        model.projection_calls(registry, &projection, &mut |call| {
                            assert_eq!(runtime::call_index(&model, &call), if !bf16 && calls == 0 { dequant } else { expected });
                            let Command::Kernel { parameters, .. } = call else { panic!("kernel") };
                            if bf16 || calls == 1 {
                                assert_eq!(parameters.len(), 360);
                                assert_eq!(u32::from_le_bytes(parameters[252..256].try_into().unwrap()), if bf16 && calls == 1 { 1f32.to_bits() } else { 0 });
                            }
                            calls += 1;
                            Ok(())
                        }).unwrap();
                        assert_eq!(calls, 2);
                        seen[if bf16 { usize::from(expected == 46) } else { 2 }] = true;
                    }
                }
                assert_eq!(seen, [true; 3]);
            });
        }).unwrap().join().unwrap();
    }
}
