// SPDX-License-Identifier: MIT
//! Original Flash CUTLASS parameter ABI evaluated from the production Image recipe.
use modelos_core::gpu::program::{Launch, Recipe};
fn recipe() -> Recipe<'static> {
    static BYTES: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    Recipe::parse(BYTES.get_or_init(|| {
        let output = std::process::Command::new("python3")
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
            .args(["-c", r#"
import sys
from tools.arch.flash import launch_recipe
from models.flash.weights import GEOMETRY
g=dict.fromkeys((name for name,_ in GEOMETRY),1)
g.update(n=2560,hc=4,lr=320,head_dim=256,eps=1)
sys.stdout.buffer.write(launch_recipe(g,128,1,[(8,0,64,128,128,1,0,0,600,601)], roles={}))
"#]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        output.stdout
    })).unwrap()
}
fn matrix(recipe: &Recipe<'_>, args: &[i64; 6], addresses: &[u64; 3]) -> Launch<360> {
    let name: &[u8] = if args[1] % 128 == 0 { b"matrix_wide" } else { b"matrix_narrow" };
    recipe.launch_frame(recipe.entry(name).unwrap(), args, addresses).unwrap()
}
fn word(p: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(p[i..i + 4].try_into().unwrap())
}
fn signed(p: &[u8], i: usize) -> i64 {
    i64::from_le_bytes(p[i..i + 8].try_into().unwrap())
}
#[test]
fn original_unsplit_rows_strides_epilogue_and_datatypes() {
    let recipe = recipe();
    for (columns, narrow) in [(256, false), (124, true)] {
        for accumulate in [0, 1] {
            let l = matrix(&recipe, &[129, columns, 2560, 2568, 264, accumulate],
                &[0x100000, 0x20000000, 0x30000000]);
            assert_eq!((word(&l.parameters, 0), word(&l.parameters, 4), word(&l.parameters, 8)),
                (129, columns as u32, 2560));
            assert_eq!((word(&l.parameters, 20), word(&l.parameters, 32), word(&l.parameters, 36)),
                (1, 1, 2560));
            assert_eq!(signed(&l.parameters, 56), 2568);
            assert_eq!(signed(&l.parameters, 72), 128 - 24 * 2568);
            assert_eq!(signed(&l.parameters, 104), 128 - if narrow { 24 * 2560 } else { 56 * 2560 });
            assert_eq!((word(&l.parameters, 248), word(&l.parameters, 252)),
                (1f32.to_bits(), accumulate as u32 * 1f32.to_bits()));
            assert_eq!(&l.parameters[40..56], &[0; 16]);
            assert_eq!((l.grid, l.block, l.shared), ([6, 1, 1], [128, 1, 1], if narrow { 98304 } else { 73728 }));
        }
    }
}
#[test]
fn parameter_encoding_preserves_owner_strides_and_operand_addresses() {
    let recipe = recipe();
    let addresses = [0x100001, 0x20000008, (1 << 57) - 16];
    let l = matrix(&recipe, &[129, 256, 2560, 2552, 252, 0], &addresses);
    assert_eq!(signed(&l.parameters, 56), 2552);
    for (i, factor) in [4, 8, -4, -4, 32, 128, 256, 64].into_iter().enumerate() {
        for at in [120 + 8*i, 184 + 8*i] {
            assert_eq!(signed(&l.parameters, at), factor * 252);
        }
    }
    for (at, value) in [(280, addresses[0]), (288, addresses[1]), (296, addresses[2]), (304, addresses[2])] {
        assert_eq!(u64::from_le_bytes(l.parameters[at..at + 8].try_into().unwrap()), value);
    }
}
#[test]
fn grid_tiles_rows_and_columns_at_all_swizzle_boundaries() {
    let recipe = recipe();
    for rows in [0, 1, 64, 65, 129] {
        for columns in [4, 64, 124, 128, 192, 256, 320, 384, 512, 640, 704, 768, 896] {
            let tile = if columns % 128 == 0 { 128 } else { 64 };
            let tiles = (columns + tile - 1) / tile;
            let log = if tiles >= 6 { 3 } else if tiles >= 3 { 2 } else if tiles >= 2 { 1 } else { 0 };
            let swizzle = 1 << log;
            let l = matrix(&recipe, &[rows, columns, 7, 9, 125, 0], &[0, 0x20008, 1 << 57]);
            assert_eq!(word(&l.parameters, 36), 64);
            assert_eq!((word(&l.parameters, 12), word(&l.parameters, 16), word(&l.parameters, 24)),
                (((rows + 63) / 64) as u32, tiles as u32, log));
            assert_eq!(l.grid, [((rows + 63) / 64) as u32 * swizzle, (tiles as u32).div_ceil(swizzle), 1]);
        }
    }
}

#[test]
fn original_fast_divisor_represents_exact_u32_division() {
    let recipe = recipe();
    let (entry, _) = recipe.select(b"mmq", &[8, 128, 1], 170).unwrap();
    for d in [1, 2, 3, 7, 16, 127, 640, 2560, 65537, 0x80000001, u32::MAX] {
        let launch = recipe.launch_frame::<256>(entry, &[1, 128, i64::from(d), 1, 1, 170], &[0; 7]).unwrap();
        let [mp, l, stored] = core::array::from_fn(|i| word(launch.bytes(), 56 + 4*i));
        assert_eq!(stored, d);
        for n in [0, 1, 17, 65535, 0x7fffffff, 0xfffffffe, u32::MAX] {
            let hi = (u64::from(n) * u64::from(mp)) >> 32;
            assert_eq!(((u64::from(n) + hi) >> l) as u32, n / d, "n={n} d={d}");
        }
    }
}
