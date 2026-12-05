// SPDX-License-Identifier: MIT
extern crate std;
use super::*;
use crate::flash::{self, Model, vocabulary as v};
use modelos_core::{memory::state::transfer::MappedRange, model::graph::Resolved};
use std::vec::Vec;
#[path = "../../../tests/support/flash_catalogue.rs"]
mod catalogue;
#[path = "../../../tests/support/gpu_program.rs"]
mod support;

fn source() -> &'static serde_json::Value {
    static SOURCE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    SOURCE.get_or_init(|| {
        crate::flash::runtime::tests::original_capture(r#"
keys=('row_top_prob_split_kernel','map_ids_kernel','mtp_select_kernel')
out=[]
for p in a.programs['programs']:
 if not p['name'].startswith('mtp-draft-'):continue
 calls=[]
 for c in a.invocations(p['name'],tolerate_missing=True):
  if c['values'] is None or not any(k in c['name'] for k in keys):continue
  pub=next(v for v in p['publications'] if v['seq']==c['publication'])
  size=max(at+n for _,at,n in c['layout']);raw=a.parameter_bytes(pub,c['constant0']+0x380,size)
  calls.append(dict(name=c['name'],values=c['values'],parameters=list(raw),layout=c['layout'],grid=c['grid'],block=c['block']))
 out.extend(calls[i:i+3] for i in range(0,len(calls),3))
print(json.dumps(out))
"#)
    })
}

fn padding(index: usize, raw: &mut [u8]) {
    match index {
        0 => raw[12..16].fill(0),
        2 => raw[60..64].fill(0),
        _ => {}
    }
}
const KEYS: [u32; 3] = [PROBABILITY_KEY, MAP_KEY, SELECT_KEY];

#[test]
fn original_mtp_head_tail_arguments_and_registered_layouts() {
    std::thread::Builder::new().stack_size(16 << 20).spawn(|| {
        let data = flash::runtime::tests::physical_parts().unwrap();
        let mut model = Model::parse(&data).unwrap();
        model.prompt = flash::Prompt::parse(catalogue::load()).unwrap();
        flash::runtime::tests::with_entries(&model, |registry| {
            let (_weights, maps) = flash::runtime::tests::mapped_weights(&model);
            let mut maps: Vec<_> = maps.iter().collect();
            let mut owner = support::Owner::new();
            let arena = owner.map(0xb800000000, 16 << 20);
            let r = |i: u64| MappedRange::new(&arena, i << 20, 1 << 20);
            maps.push(&arena);
            unsafe { model.prompt().weights().bind(&maps) };
            let mut operands = [Resolved { index: 0, kind: 0, value: 0, bytes: 0 }; 11];
            for (i, operand) in operands[1..].iter_mut().enumerate() {
                *operand = Resolved { index: 0, kind: 0, value: r(i as u64).address(), bytes: r(i as u64).bytes() };
            }
            let vocabulary_calls = v::Vocabulary { model: &model, registry, operands: &maps,
                banks: v::BankGroups::new(&[], 1), plans: &[], positions: None, input: None, patch_copies: false };
            let p = flash::Prompt::parse(catalogue::load()).unwrap();
            assert_eq!(TOP_ROW_BYTES, 144);
            let layouts: &[&[(u16, u16)]] = &[
                &[(0, 8), (8, 4), (16, 8), (24, 8), (32, 8)],
                &[(0, 8), (8, 8), (16, 4)],
                &[(0, 8), (8, 8), (16, 8), (24, 8), (32, 8), (40, 8), (48, 8), (56, 4), (64, 8), (72, 8)],
            ];
            for (key, layout) in KEYS.into_iter().zip(layouts) {
                let role = key;
                let e = p.kernel(role).unwrap().unwrap();
                let c = modelos_core::gpu::Cubin::parse(p.module(e.module).unwrap()).unwrap();
                let k = c.kernel(e.name).unwrap();
                let mut actual: Vec<_> = k
                    .parameters()
                    .map(|v| {
                        let v = v.unwrap();
                        (v.offset, v.bytes)
                    })
                    .collect();
                actual.sort();
                assert_eq!(actual, *layout);
            }
            let vocabulary = model.prompt().weights().global(6 + flash::mtp::tensor::FRONT_COUNT).unwrap().data;
            let mut counts = [0; 3];
            for group in source().as_array().unwrap() {
                let group = group.as_array().unwrap();
                assert_eq!(group.len(), 3);
                operands[0].value = group[2]["values"][7].as_u64().unwrap();
                let actual = v::tests::observe(&vocabulary_calls, "native_mtp_head_tail", 0, 1, &operands, PROBABILITY_KEY);
                assert_eq!(actual.len(), 3);
                for (i, c) in group.iter().enumerate() {
                    assert!(c["name"].as_str().unwrap().ends_with(flash::runtime::tests::kernel_name(KEYS[i])));
                    let v: Vec<u64> = serde_json::from_value(c["values"].clone()).unwrap();
                    let mut raw: Vec<u8> = serde_json::from_value(c["parameters"].clone()).unwrap();
                    padding(i, &mut raw);
                    let pointers: &[(usize, u64)] = match i {
                        0 => &[(0, r(0).address()), (16, r(1).address()), (24, r(2).address()), (32, r(3).address())],
                        1 => &[(0, r(1).address()), (8, vocabulary)],
                        _ => &[(0, r(4).address()), (16, r(1).address()), (24, r(5).address()), (32, r(6).address()),
                            (40, r(7).address()), (48, r(8).address()), (64, r(2).address()), (72, r(9).address())],
                    };
                    for &(at, address) in pointers {
                        assert_eq!(u64::from_le_bytes(actual[i].bytes[at..at + 8].try_into().unwrap()), address);
                        raw[at..at + 8].copy_from_slice(&address.to_le_bytes());
                    }
                    assert_eq!(actual[i].bytes, raw);
                    assert_eq!(model.prompt().program_ordinal(actual[i].role), model.prompt().program_ordinal(KEYS[i]));
                    let (grid, threads) = match i {
                        0 => ([8, 1, 1], 128),
                        1 => ([1, 1, 1], 64),
                        _ => ([1, 1, 1], 256),
                    };
                    assert_eq!(actual[i].grid, grid);
                    assert_eq!(actual[i].block, [threads, 1, 1]);
                    assert_eq!(c["grid"], serde_json::json!(grid));
                    assert_eq!(c["block"], serde_json::json!([threads, 1, 1]));
                    match i {
                        0 => assert_eq!(v[1], 58963),
                        1 => assert_eq!(v[2], 1),
                        _ => assert_eq!(v[1], 10240),
                    };
                    counts[i] += 1;
                }
            }
            assert!(counts.iter().all(|&n| n > 0));
            std::println!("Original MTP probability/map/select calls: {counts:?}");
        });
    }).unwrap().join().unwrap();
}
