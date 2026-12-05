// SPDX-License-Identifier: MIT
extern crate std;
use super::*;
use crate::flash::{
    self,
    vocabulary as V,
    Model,
};
use modelos_core::{
    gpu::{page_tables::Mapping, program::Sequence, entry::DriverWindows, launch::LocalStorage},
    model::graph::Resolved,
};
use std::vec::Vec;
#[path = "../../../tests/support/flash_catalogue.rs"]
mod catalogue;
#[path = "../../../tests/support/gpu_program.rs"]
mod support;
use support::Owner;

fn operands(rows: u32, arena: &Mapping) -> [Resolved; 11] {
    let layout = ScratchLayout::new(rows);
    let hits = u64::from(layout.hits);
    let blocks = u64::from(rows) * u64::from(EMBEDDING / 32);
    let mut offset = 0;
    [u64::from(rows) * u64::from(EMBEDDING) * 4, hits * 4,
        hits * 8, (hits + 1) * 4, 8, hits * 4, hits * 4,
        blocks * 34, blocks * 4, layout.bytes, hits * u64::from(EMBEDDING) * 4,
    ].map(|bytes| {
        let r = Resolved { value: arena.virtual_address() + offset, bytes, ..Resolved::default() };
        offset = (offset + bytes).next_multiple_of(256);
        r
    })
}
use crate::flash::runtime::tests::ObservedCall as Observed;

fn pointer(c: &Observed, at: u64) -> u64 {
    unsafe { modelos_core::image::record::<u64>(&c.bytes, at) }.unwrap()
}
#[test]
fn mapped_s2_calls_keep_original_dataflow_and_refuse_unbound_operands() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let data = flash::runtime::tests::physical_parts().unwrap();
            let mut model = Model::parse(&data).unwrap();
            model.prompt = flash::Prompt::parse(catalogue::load()).unwrap();
            let source = crate::flash::runtime::tests::original_capture(r#"
keys=('group_resident_kernel','quantize_q8_0_scaled_kernel','gu_grouped_t_kernel',
      'swiglu_quantize_q8_0_scaled_kernel','down_grouped_t_kernel')
out=[]
for p in a.programs['programs']:
 if not p['name'].startswith('mtp-draft-'):continue
 for c in a.invocations(p['name'],tolerate_missing=True):
  if c['values'] is None or not any(k in c['name'] for k in keys):continue
  pub=next(v for v in p['publications'] if v['seq']==c['publication'])
  size=max(off+n for _,off,n in c['layout'])
  raw=a.parameter_bytes(pub,c['constant0']+0x380,size)
  out.append(dict(program=p['name'],name=c['name'],values=c['values'],parameters=list(raw),
   layout=c['layout'],grid=c['grid'],block=c['block']))
print(json.dumps(out))
"#);
            crate::flash::runtime::tests::with_entries(&model, |registry| {
                let (_weight_owner, weight_maps) = crate::flash::runtime::tests::mapped_weights(&model);
                let weight_refs: std::vec::Vec<_> = weight_maps.iter().collect();
                unsafe { model.prompt().weights().bind(&weight_refs) };
                let asset = model.prompt().weights().global(4 + 3 + crate::flash::mtp::tensor::COUNT).unwrap();
                let mut owner = Owner::new();
                let pool = owner.map(asset.data, u64::from(asset.ne0));
                let arena = owner.map(0xb800000000, 2 << 20);
                let maps = [&pool, &arena];
                let keys = [288, 289, 290, 291, 292];
                for rows in 1..=8 {
                    let p = operands(rows, &arena);
                    let l = ScratchLayout::new(rows);
                    assert_eq!((l.hidden_offset, l.scales_offset, l.bytes),
                        (u64::from(rows) * 51_200, u64::from(rows) * 58_000, u64::from(rows) * 58_800));
                    let vocabulary = V::Vocabulary { model: &model, registry, operands: &maps,
                        banks: V::BankGroups::new(&[], rows), plans: &[], positions: None, input: None, patch_copies: false };
                    let calls = V::tests::observe(&vocabulary, "native_mtp_experts", 0, rows, &p, 288);
                    assert_eq!(calls.len(), 5);
                    for (c, key) in calls.iter().zip(keys) {
                        assert_eq!(c.role, key);
                        assert_eq!(c.shared, registry.role(model.prompt.program_role(key)).unwrap()
                            .resources().shared_section_bytes.max(1024).next_multiple_of(128));
                        assert!(c.cluster.is_none());
                    }
                    assert_eq!(pointer(&calls[0], 16), asset.data);
                    assert_eq!(pointer(&calls[0], 24), 1382400);
                    assert_eq!(
                        unsafe { modelos_core::image::record::<u32>(&calls[0].bytes, 8) }.unwrap(),
                        rows * 10
                    );
                    assert_eq!(pointer(&calls[1], 24), u64::from(rows) * 80);
                    assert_eq!(pointer(&calls[2], 32), pointer(&calls[1], 8));
                    assert_eq!(pointer(&calls[2], 40), pointer(&calls[1], 16));
                    assert_eq!(pointer(&calls[2], 48), pointer(&calls[3], 0));
                    assert_eq!(pointer(&calls[3], 8), u64::from(rows) * 10 * u64::from(FF));
                    assert_eq!(
                        pointer(&calls[3], 16),
                        p[9].value + l.hidden_offset
                    );
                    assert_eq!(
                        pointer(&calls[3], 24),
                        p[9].value + l.scales_offset
                    );
                    assert_eq!(pointer(&calls[4], 32), pointer(&calls[3], 16));
                    assert_eq!(pointer(&calls[4], 40), pointer(&calls[3], 24));
                    assert_eq!(pointer(&calls[4], 48), p[10].value);
                    assert_eq!(
                        calls.iter().map(|c| c.grid).collect::<Vec<_>>(),
                        [
                            [1, 1, 1],
                            [20 * rows, 1, 1],
                            [40, 10 * rows, 1],
                            [25 * rows, 1, 1],
                            [40, 10 * rows, 1]
                        ]
                    );
                    assert_eq!(
                        calls.iter().map(|c| c.block).collect::<Vec<_>>(),
                        [
                            [128, 1, 1],
                            [128, 1, 1],
                            [256, 1, 1],
                            [256, 1, 1],
                            [256, 1, 1]
                        ]
                    );
                    if rows == 1 {
                        let mut counts = [0; 5];
                        for c in source.as_array().unwrap() {
                            let index = keys
                                .iter()
                                .position(|k| c["name"].as_str().unwrap().ends_with(crate::flash::runtime::tests::kernel_name(*k)))
                                .unwrap();
                            counts[index] += 1;
                            let mut raw: Vec<u8> =
                                serde_json::from_value(c["parameters"].clone()).unwrap();
                            let pointers: &[usize] = match index {
                                0 => &[0, 5, 6, 7, 8, 9],
                                1 => &[0, 1, 2],
                                2 => &[0, 1, 2, 3, 4, 5, 6],
                                3 => &[0, 2, 3],
                                _ => &[0, 1, 2, 3, 4, 5, 6],
                            };
                            for field in c["layout"].as_array().unwrap() {
                                if pointers.contains(&(field[0].as_u64().unwrap() as usize)) {
                                    let at = field[1].as_u64().unwrap() as usize;
                                    raw[at..at + 8].copy_from_slice(&calls[index].bytes[at..at + 8]);
                                }
                            }
                            // Preserve all scalar bits and the immutable pool pointer;
                            // relocate only named activation/table/output operands.
                            assert_eq!(raw, calls[index].bytes);
                            assert_eq!(c["grid"], serde_json::json!(calls[index].grid));
                            assert_eq!(c["block"], serde_json::json!(calls[index].block));
                        }
                        assert_eq!(counts, [18; 5]);
                    }
                    for operands in [&maps[..], &maps[..1], &maps[1..]] {
                        let accepted = operands.len() == maps.len();
                        let windows = DriverWindows { shared: 0x5000000000, local: 0x5800000000 };
                        let local = LocalStorage { address: 0x6000000000, bytes: 1 << 30, bytes_per_thread: 1 << 20, tpc_slots: 512 };
                        let (mut bytes, mut push, mut slots) = (std::vec![0; 1 << 20], [0; 1024], [core::mem::MaybeUninit::uninit(); 128]);
                        let mut sequence = Sequence::new(&mut bytes, 0x4000000000, &mut push, &windows, &local,
                            0x4100000000, 1, false, &mut slots, &[], None, None);
                        let result = V::Vocabulary { operands, ..vocabulary }
                            .emit(&mut sequence, "native_mtp_experts", 0, rows, &p, &mut Vec::new());
                        assert_eq!(result.is_ok(), accepted);
                        assert_eq!(sequence.finish_template().map(|p| p.recording.kernels),
                            if accepted { Ok(5) } else { Err(modelos_core::gpu::Error::Invalid) });
                    }
                }
            });
        })
        .unwrap()
        .join()
        .unwrap();
}
