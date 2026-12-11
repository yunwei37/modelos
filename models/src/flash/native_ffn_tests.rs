// SPDX-License-Identifier: MIT
extern crate std;
use super::*;
use std::vec::Vec;
#[path = "../../../tests/support/flash_catalogue.rs"]
mod catalogue;
#[path = "../../../tests/support/gpu_program.rs"]
mod support;
#[test]
fn expert_input_quantizer_keeps_original_i64_abi_and_separate_image() {
    let source = super::tests::source();
    let calls: Vec<_> = source.as_array().unwrap().iter().filter(|c| c["kind"] == "expert_quantize").collect();
    assert_eq!(calls.len(), 5);
    for call in calls {
        let raw: Vec<u8> = serde_json::from_value(call["parameters"].clone()).unwrap();
        let args = unsafe { modelos_core::image::record::<[u64; 3]>(&raw, 0) }.unwrap();
        assert_eq!(raw.len(), 24);
        assert_eq!(args[2], call["rows"].as_u64().unwrap() * 2560);
        assert!(call["name"]
            .as_str()
            .unwrap()
            .ends_with(crate::flash::runtime::tests::kernel_name(EXPERT_QUANTIZE_KEY)));
        assert_eq!(call["grid"], serde_json::json!([args[2].div_ceil(256), 1, 1]));
        assert_eq!(call["block"], serde_json::json!([256, 1, 1]));
    }
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let data = crate::flash::runtime::tests::physical_parts().unwrap();
            let mut model = crate::flash::Model::parse(&data).unwrap();
            model.prompt = crate::flash::Prompt::parse(catalogue::load()).unwrap();
            crate::flash::runtime::tests::with_entries(&model, |registry| {
                let mut owner = support::Owner::new();
                let input = owner.map(0xdd00000000, 512 * 2560 * 4);
                let output = owner.map(0xdd01000000, 512 * 80 * 36);
                for rows in (1..=8).chain([16, 32, 448, 512]) {
                    use crate::flash::vocabulary as V;
                    use modelos_core::model::graph::Resolved;
                    let maps = [&input, &output];
                    let vocabulary = V::Vocabulary { model: &model, registry, operands: &maps,
                        banks: V::BankGroups::new(&[], rows), plans: &[], positions: None, input: None, patch_copies: false };
                    let operands = [Resolved { index: 0, kind: 0, value: input.virtual_address(), bytes: input.bytes() },
                        Resolved { index: 0, kind: 0, value: output.virtual_address(), bytes: output.bytes() },
                        Resolved { index: 0, kind: 0, value: 2560, bytes: 0 }];
                    let calls = V::tests::observe(&vocabulary, "native_expert_quantize", 0, rows, &operands, EXPERT_QUANTIZE_KEY);
                    assert_eq!(calls.len(), 1);
                    let call = &calls[0];
                    let args = unsafe { modelos_core::image::record::<[u64; 3]>(&call.bytes, 0) }.unwrap();
                    assert_eq!(args, [input.virtual_address(), output.virtual_address(), u64::from(rows) * 2560]);
                    assert_eq!(call.grid, [rows * 10, 1, 1]);
                    assert_eq!(call.block, [256, 1, 1]);
                    assert_eq!((call.role, call.cluster, call.shared), (EXPERT_QUANTIZE_KEY, None, 1024));
                    let range = modelos_core::memory::state::transfer::MappedRange::new(&input, 0, input.bytes());
                    let plans = [V::GroupPlan { resident: true, device_plan: true, table: range, routed: range, slots: range,
                        groups: GroupTables { pointers: range, starts: range, counts: range, tokens: range, destinations: range },
                        mixed: range, hidden: range, exchange: None, join: V::JoinPolicy { strategy: range, targets: range } }];
                    let vocabulary = V::Vocabulary { plans: &plans, ..vocabulary };
                    let calls = V::tests::observe(&vocabulary, "expert_groups", 0, rows, &[], 267);
                    let expected = if rows <= 8 { (rows * 10).min(16) } else { (rows * 10).min(model.experts().experts()) };
                    let f = model.experts().format(0).unwrap();
                    assert_eq!((calls[0].grid, calls[1].grid), ([f.ff / 32, expected, 1], [f.n.div_ceil(if f.down_type == 20 { 32 } else { 16 }), expected, 1]));
                    assert_eq!((calls[0].bytes.len(), calls[1].bytes.len(), calls.len()), (136, 136, 2));
                }
            });
        })
        .unwrap()
        .join()
        .unwrap();
}
