// SPDX-License-Identifier: MIT
//! ABI/layout evidence from original window parameter blocks, no GPU launch.
extern crate std;
use crate::flash::{self, Model};
use modelos_core::gpu::Cubin;
use std::vec::Vec;

#[test]
fn fused_rows_and_multi_tail_match_the_original_cubin_and_captured_windows() {
    let data = flash::runtime::tests::physical_parts().unwrap();
    let model = Model::parse(&data).unwrap();
    let module = std::fs::read(
        "/workspaces/build/core-strata/runs/20261111T074843Z-matrix/kernels/module-352-48.cubin",
    )
    .unwrap();
    let cubin = Cubin::parse(&module).unwrap();
    let mut loaded = std::vec![0; cubin.image_bytes().unwrap()];
    cubin.load_with(&mut loaded, 0, |_| None).unwrap();
    let source=cubin.kernel("_ZN6strata7kernels44_GLOBAL__N__4a361e29_11_fused_gr_cu_ba228eea17gr_down_v4_kernelILi6ELb1ELb0ELi2EEEvNS1_7GrMultiEPfS4_").unwrap();
    let mut fields: Vec<_> = source
        .parameters()
        .map(|p| {
            let p = p.unwrap();
            (p.offset as usize, p.bytes as usize)
        })
        .collect();
    fields.sort();
    assert_eq!(
        fields,
        [(0, 1360), (1360, 8), (1368, 8)]
    );
    let image = model.image();
    let controls = image.controls();
    let captured_parameters = |address: u64| -> &[u8] {
        for i in 0..controls.maps() {
            let a = controls.alias(i);
            let b = controls.bank(a.bank);
            if address < a.va || address + 1376 > a.va + b.bytes {
                continue;
            }
            let offset = address - a.va;
            for j in b.first..b.first + b.count {
                let s = controls.span(j);
                if s.offset <= offset && offset + 1376 <= s.offset + s.bytes {
                    assert_eq!(s.kind, 1);
                    let at = (s.source + offset - s.offset) as usize;
                    return &data[at..at + 1376];
                }
            }
        }
        panic!("original parameter initializer")
    };
    let mut programs = std::fs::File::open(
        "/workspaces/modelos/jobs/item9-flash-agent-8k-20261123/family/programs/programs.bin",
    )
    .unwrap();
    use std::io::{Read, Seek, SeekFrom};
    let mut found = 0;
    for i in 0..image.graphs.count() {
        let t = image.graphs.get(i).unwrap();
        if t.kind() != modelos_core::image::TEMPLATE_WINDOW {
            continue;
        }
        let heads:Vec<_>=[0,1].iter().map(|pdl| {
            let name=std::format!("_ZN6strata7kernels44_GLOBAL__N__4a361e29_11_fused_gr_cu_ba228eea17gr_down_v4_kernelILi{}ELb1ELb{}ELi2EEEvNS1_7GrMultiEPfS4_",t.rows(),pdl);
            let entry=cubin.kernel(&name).unwrap();
            let at=cubin.section_offset(entry.text.index).unwrap().checked_add(entry.entry_offset).unwrap();
            &loaded[at..at+96]
        }).collect();
        // PDL and ordinary entries share this argument ABI. This fixture
        // admits neither launch variant and tests their row data only.
        let q = (0..t.qmds())
            .map(|i| t.qmd(i).words)
            .find(|q| {
                let program = (u64::from(q[32]) << 4) | (u64::from(q[33] & 0x1fffff) << 36);
                (0..image.program_aliases()).any(|i| {
                    let a = image.alias(i);
                    let b = image.bank(a.bank);
                    if program < a.va || program + 96 > a.va + b.bytes {
                        return false;
                    }
                    programs
                        .seek(SeekFrom::Start(b.source + program - a.va))
                        .unwrap();
                    let mut code = [0; 96];
                    programs.read_exact(&mut code).unwrap();
                    heads.iter().any(|head| code == *head)
                })
            })
            .expect("original v4 down ABI");
        let cb0 = (u64::from(q[42]) << 6) | (u64::from(q[43] & 0x7ffff) << 38);
        let raw = captured_parameters(cb0 + 0x380);
        for i in 0..t.rows() as usize { assert!(raw[i * 168 + 16] <= 1); }
        assert_eq!(
            u32::from_le_bytes(raw[1352..1356].try_into().unwrap()),
            t.rows()
        );
        let wide = |at| u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
        model.recipe.stage(b"native_hc", 0, |name| Ok(match name {
            b"rows" => i64::from(t.rows()), b"previous" => i64::from(raw[16] != 0),
            b"eps" => i64::from(u32::from_le_bytes(raw[72..76].try_into().unwrap())), b"injected" => i64::from(wide(64) != 0),
            _ => unreachable!(),
        }), &[0, 80, 88, 96, 104, 1360, 24, 32, 40, 48, 56, 64].map(wide),
        (&|_| (0, 0), &[]), &mut |step, _| {
            let modelos_core::gpu::program::Step::Kernel { parameters, .. } = step else { panic!("kernel") };
            let start = if raw[16] != 0 { 24 } else { 40 };
            for i in 0..t.rows() as usize {
                for (offset, bytes) in [(0,17),(start,72-start),(72,4),(80,88)] {
                    let at = i * 168 + offset;
                    assert_eq!(&parameters[at..at+bytes], &raw[at..at+bytes]);
                }
            }
            assert_eq!(&parameters[1344..1356], &raw[1344..1356]);
            assert_eq!(&parameters[1360..], &raw[1360..]);
            Ok(())
        }).unwrap();
        found += 1;
    }
    assert_eq!(found, 5, "all retained window widths1/2/4/5/6");
    let g = model.prompt().weights().geometry();
    let addresses: Vec<_> = (1..=15).map(|i| i * 0x100000u64).collect();
    for rows in [1, 32, 33, 129] {
        for separate in [0, 1] {
            model.recipe.stage(b"hc_read", 0, |name| Ok(match name {
                b"rows" => rows, b"eps" => i64::from(g.eps.to_bits()),
                b"normalized" => 0, b"injected" => 1, b"separate" => separate,
                _ => unreachable!(),
            }), &addresses, (&|_| (0, 0), &[]), &mut |step, _| {
                let modelos_core::gpu::program::Step::Kernel { role, parameters, grid, block, shared } = step else { panic!("kernel") };
                if [model.prompt().program_role(44), model.prompt().program_role(46)].contains(&role) {
                    let output = u64::from_le_bytes(parameters[296..304].try_into().unwrap());
                    let (x,w,n,k,stride) = if output == addresses[3] { (2,12,g.lr,g.n*g.hc,g.lr) }
                        else if output == addresses[5] { (4,13,g.n*g.hc,g.lr,g.n*g.hc) }
                        else { assert_eq!(output, addresses[10]); (2,14,g.hc,g.n*g.hc,8) };
                    let reference = model.recipe.launch_frame::<360>(model.recipe.entry(
                        if n % 128 == 0 { b"matrix_wide" } else { b"matrix_narrow" }).unwrap(),
                        &[rows, i64::from(n), i64::from(k), i64::from(k), i64::from(stride), 0],
                        &[addresses[x], addresses[w], output]).unwrap();
                    assert_eq!((parameters,grid,block,shared), (reference.bytes(),reference.grid,reference.block,reference.shared));
                }
                Ok(())
            }).unwrap();
        }
    }
}
