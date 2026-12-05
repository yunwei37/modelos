// SPDX-License-Identifier: MIT
extern crate std;
use super::*;
use crate::flash::{self, native_mmvf, Model, vocabulary as v};
use modelos_core::{gpu::{page_tables::Mapping, Error}, memory::state::transfer::MappedRange, model::graph::Resolved};
use modelos_core::image::{BankBinding, Part};
const COPY_KEY: u32 = crate::flash::native_qsa::SNAPSHOT_KEY;
// The retained reader labels this loaded vector-copy head as scalar copy.
// Original copy_from_mapped defines its actual 16-byte unit.
const SOURCE_NORM_LABEL: &str = "17weighted_rms_normILi256EEEvPKfS4_Pfif";
const SOURCE_COPY_LABEL: &str = "15copy_i32_kernelEPiPKil";
use std::vec::Vec;
#[path = "../../../tests/support/flash_catalogue.rs"]
mod catalogue;
#[path = "../../../tests/support/gpu_program.rs"]
mod support;
fn state_maps(model: &Model<'_>, owner: &mut support::Owner) -> Vec<Mapping> {
    let schema = model.slot_schema(0);
    if schema.ranges() != 0 {
        return (0..schema.ranges())
            .map(|i| {
                let (_, address, bytes) = schema.range(i);
                owner.map(address, bytes)
            })
            .collect();
    }
    let (at, bytes) =
        crate::flash::state::Shape::parse(model.image().part(Part::State).unwrap().unwrap()).unwrap().ple_history();
    let lo = at & !4095;
    std::vec![owner.map(lo, (at + bytes).next_multiple_of(4096) - lo)]
}
fn weights(model: &Model<'_>, owner: &mut support::Owner, states: &[Mapping]) -> Vec<Mapping> {
    let w = model.prompt().weights();
    let mut spans = Vec::new();
    for role in 32..=36 {
        let t = w.tensor(1, role).unwrap();
        let bytes = u64::from(t.ne0) * u64::from(t.ne1.max(1)) * if t.kind == 0 { 4 } else { 2 };
        spans.push((t.data & !4095, (t.data + bytes).next_multiple_of(4096)));
    }
    let at = w.state().unwrap().ple_conv;
    spans.push((at & !4095, (at + 4 * 4 * 2560 * 2).next_multiple_of(4096)));
    spans.sort();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (a, b) in spans {
        if let Some(last) = merged.last_mut().filter(|last| a <= last.1) {
            last.1 = last.1.max(b);
        } else {
            merged.push((a, b));
        }
    }
    merged
        .into_iter()
        .filter(|&(a, b)| {
            !states
                .iter()
                .any(|m| m.virtual_address() <= a && b <= m.virtual_address() + m.bytes())
        })
        .map(|(a, b)| owner.map(a, b - a))
        .collect()
}
fn buffers(rows: u32, arena: &Mapping) -> [MappedRange<'_>; 10] {
    let n = 2560 * 4;
    let d = 4 * n;
    let mut offset = 0;
    [u64::from(rows) * n, u64::from(rows) * d, u64::from(rows) * d,
        u64::from(rows) * n, d, d, 16, d, d, u64::from(rows) * 9 * d].map(|bytes| {
        let r = MappedRange::new(arena, offset, bytes);
        offset = (offset + bytes).next_multiple_of(256);
        r
    })
}
use crate::flash::runtime::tests::ObservedCall as Observed;
fn scalar_bytes(name: &str, bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let offsets: &[usize] = if name.contains("bf16_f32_mmvf_multi_kernel") {
        &[0, 16, 24]
    } else if name.ends_with(crate::flash::runtime::tests::kernel_name(CONV_KEY)) {
        &[0, 8, 16, 24, 32, 40, 48]
    } else if name.ends_with(crate::flash::runtime::tests::kernel_name(ADVANCE_KEY))
        || name.ends_with(crate::flash::runtime::tests::kernel_name(COPY_KEY))
        || name.ends_with(SOURCE_COPY_LABEL)
    {
        &[0, 8]
    } else {
        &[0, 8, 16]
    };
    for &at in offsets {
        out[at..at + 8].fill(0);
    }
    out
}
#[test]
fn mapped_native_ple_preserves_original_projections_history_order_and_all_operand_leases() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let data = flash::runtime::tests::physical_parts().unwrap();
            let mut model = Model::parse(&data).unwrap();
            model.prompt = flash::Prompt::parse(catalogue::load()).unwrap();
            crate::flash::runtime::tests::with_entries(&model, |registry| {
                let name = |call: &Observed| model.prompt().kernel(call.role).unwrap().unwrap().name;
                let mut owner = support::Owner::new();
                let states = state_maps(&model, &mut owner);
                let state_refs: Vec<_> = states.iter().collect();
                let bank = unsafe {
                    BankBinding::after_activation(model.slot_schema(0), &state_refs, None)
                };
                let learned = weights(&model, &mut owner, &states);
                let arena = owner.map(0xb800000000, 8 << 20);
                let mut maps = state_refs.clone();
                maps.extend(learned.iter());
                maps.push(&arena);
                let source: serde_json::Value = serde_json::from_slice(
                    &std::fs::read(catalogue::source_path(
                        "/workspaces/.agent-state/lanes/ws/dev/flash-compose/native-ple-source.json",
                    ))
                    .unwrap(),
                )
                .unwrap();
                for rows in 1..=8 {
                    let p = buffers(rows, &arena);
                    let groups = [v::BankGroup::new(&bank, 0, rows)];
                    let calls = v::tests::observe(&v::Vocabulary { model: &model, registry, operands: &maps,
                        banks: v::BankGroups::new(&groups, rows), plans: &[], positions: None, input: None, patch_copies: false },
                        "native_ple", 0, rows, &p.map(|r| Resolved { index: 0, kind: 0, value: r.address(), bytes: r.bytes() }), NORM_KEY);
                    // QMD shared includes the entry allocation and hardware minimum, with zero dynamic bytes.
                    assert!(calls.iter().all(|c| c.cluster.is_none() && c.shared == model.entry(registry, c.role).unwrap()
                        .resources().shared_section_bytes.max(1024).next_multiple_of(128)));
                    assert_eq!(calls.len(), 2 + 8 * rows as usize);
                    let history =
                        crate::flash::state::Shape::parse(model.image().part(Part::State).unwrap().unwrap()).unwrap().ple_history()
                            .0;
                    for row in 0..rows as usize {
                        let c = &calls[2 + 8 * row..2 + 8 * (row + 1)];
                        for (v, key) in c.iter().zip([
                            NORM_KEY,
                            NORM_KEY,
                            GATE_KEY,
                            BROADCAST_KEY,
                            NORM_KEY,
                            CONV_KEY,
                            ADVANCE_KEY,
                            COPY_KEY,
                        ]) {
                            assert!(name(v).ends_with(crate::flash::runtime::tests::kernel_name(key)));
                        }
                        let arg = |call: usize, at: usize| u64::from_le_bytes(c[call].bytes[at..at + 8].try_into().unwrap());
                        assert_eq!(arg(0, 0), p[2].address() + row as u64 * 4 * 2560 * 4);
                        assert_eq!(arg(1, 0), p[1].address() + row as u64 * 4 * 2560 * 4);
                        assert_eq!(arg(1, 16), arg(4, 16));
                        assert_eq!(arg(4, 0), p[7].address());
                        assert_eq!(arg(5, 0), history);
                        assert_eq!(arg(5, 24), arg(5, 48));
                        assert_eq!(arg(6, 0), history);
                        assert_eq!(arg(6, 8), arg(5, 8));
                        assert_eq!(arg(7, 8), history);
                        assert_eq!(arg(7, 16), 9 * 4 * 2560 / 4);
                        assert_eq!(arg(7, 0), p[9].address() + row as u64 * arg(7, 16) * 16);
                    }
                    if let Some(window) = source
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|w| w["rows"].as_u64() == Some(u64::from(rows)))
                    {
                        let raw = window["calls"].as_array().unwrap();
                        let first = raw
                            .iter()
                            .find(|c| {
                                c["name"]
                                    .as_str()
                                    .unwrap()
                                    .ends_with(crate::flash::runtime::tests::kernel_name(flash::native_hc::POST_KEY))
                            })
                            .unwrap()["qmd"]
                            .as_u64()
                            .unwrap();
                        let end = raw
                            .iter()
                            .find(|c| {
                                c["qmd"].as_u64().unwrap() > first
                                    && c["name"].as_str().unwrap().contains("fused_gr_cu")
                            })
                            .unwrap()["qmd"]
                            .as_u64()
                            .unwrap();
                        // The multi-row source projects PLE before layer 0's
                        // boundary write; neither product reads that residual.
                        let mut original: Vec<_> = raw
                            .iter()
                            .filter(|c| {
                                c["qmd"].as_u64().unwrap() < end
                                    && c["name"]
                                        .as_str()
                                        .unwrap()
                                        .ends_with(crate::flash::runtime::tests::kernel_name(native_mmvf::key(rows).unwrap()))
                                    && [2560, 10240].contains(&c["grid"][0].as_u64().unwrap())
                            })
                            .collect();
                        assert_eq!(original.len(), 2);
                        original.extend(raw.iter().filter(|c| {
                            c["qmd"].as_u64().unwrap() > first
                                && c["qmd"].as_u64().unwrap() < end
                                && [
                                    crate::flash::runtime::tests::kernel_name(NORM_KEY),
                                    crate::flash::runtime::tests::kernel_name(GATE_KEY),
                                    crate::flash::runtime::tests::kernel_name(BROADCAST_KEY),
                                    crate::flash::runtime::tests::kernel_name(CONV_KEY),
                                    crate::flash::runtime::tests::kernel_name(ADVANCE_KEY),
                                    SOURCE_COPY_LABEL,
                                    SOURCE_NORM_LABEL,
                                ]
                                .iter()
                                .any(|key| c["name"].as_str().unwrap().ends_with(*key))
                        }));
                        assert_eq!(original.len(), calls.len());
                        for (actual, expected) in calls.iter().zip(original) {
                            let raw: Vec<u8> = expected["parameters"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|b| b.as_u64().unwrap() as u8)
                                .collect();
                            let source_name = expected["name"].as_str().unwrap();
                            if source_name != SOURCE_COPY_LABEL
                                && !source_name.ends_with(SOURCE_COPY_LABEL)
                                && !source_name.ends_with(SOURCE_NORM_LABEL)
                            {
                                assert_eq!(name(actual), source_name);
                            }
                            assert_eq!(
                                scalar_bytes(name(actual), &actual.bytes),
                                scalar_bytes(name(actual), &raw)
                            );
                            assert_eq!(serde_json::json!(actual.grid), expected["grid"]);
                            assert_eq!(serde_json::json!(actual.block), expected["block"]);
                        }
                    }
                }
                let p = buffers(8, &arena);
                let missing: Vec<_> = maps
                    .iter()
                    .copied()
                    .filter(|m| !core::ptr::eq(*m, &learned[0]))
                    .collect();
                use modelos_core::gpu::{entry::DriverWindows, launch::LocalStorage, program::Sequence};
                let windows = DriverWindows { shared: 0x5000000000, local: 0x5800000000 };
                let local = LocalStorage { address: 0x6000000000, bytes: 1 << 30, bytes_per_thread: 1 << 20, tpc_slots: 512 };
                let (mut bytes, mut push, mut slots) = (std::vec![0; 1 << 20], [0; 1024], [core::mem::MaybeUninit::uninit(); 128]);
                let mut sequence = Sequence::new(&mut bytes, 0x4000000000, &mut push, &windows, &local,
                    0x4100000000, 1, false, &mut slots, &[], None, None);
                let groups = [v::BankGroup::new(&bank, 0, 8)];
                assert!(v::Vocabulary { model: &model, registry, operands: &missing,
                    banks: v::BankGroups::new(&groups, 8), plans: &[], positions: None, input: None, patch_copies: false }
                    .emit(&mut sequence, "native_ple", 0, 8, &p.map(|r| Resolved { index: 0, kind: 0, value: r.address(), bytes: r.bytes() }), &mut Vec::new()).is_err());
                assert!(matches!(sequence.finish_template(), Err(Error::Invalid)));

            });
        })
        .unwrap()
        .join()
        .unwrap();
}
