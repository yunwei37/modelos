// SPDX-License-Identifier: MIT
// The canonical builder links the one production math object. Host tests
// link only the unchanged PLE decoder alongside generated ABI metadata.
use std::{env, path::PathBuf, process::Command};
fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .parent()
        .unwrap()
        .to_owned();
    let script = root.join("kernels/capture/cpu.py");
    println!("cargo:rerun-if-changed={}", script.display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("paths.toml").display()
    );
    let target = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("cpu_abi.rs");
    // The `cpu-expert-check` example calls the production CPU kernels through
    // their C++ symbols, so an example link needs the one production math
    // object and the C++ runtime. Examples only: adding it to every target
    // breaks other crates' build scripts.
    let math = PathBuf::from("/workspaces/core/mtp-build/offload/cpu-production/production.o");
    if math.is_file() {
        println!("cargo:rustc-link-arg-examples={}", math.display());
        // The production object is built -fno-pic, so an example links it
        // only as a non-PIE image (tests/flash_cpu_layer.py passes the same).
        println!("cargo:rustc-link-arg-examples=-no-pie");
        println!("cargo:rustc-link-arg-examples=-lstdc++");
    }
    assert!(
        Command::new("python3")
            .arg(script)
            .arg("--abi-only")
            .arg(target)
            .status()
            .unwrap()
            .success(),
        "production CPU ABI extraction failed"
    );
    default_policy(&root.join("os"));
}

/// Build the standalone policy every Instance loads for `policy::loaded` to include.
/// It links memory builtins directly and reuses the toolchain's prebuilt `core`.
fn default_policy(os: &std::path::Path) {
    for path in ["policy-default/src", "policy-default/Cargo.toml", "policy.ld", "policy-abi/src"] {
        println!("cargo:rerun-if-changed={}", os.join(path).display());
    }
    // Feature/test variants share the host object and Cargo's build lock.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = out.ancestors().nth(3).unwrap().join("policy-default");
    println!("cargo:rustc-env=MODELOS_DEFAULT_POLICY={}/x86_64-unknown-linux-gnu/release/libmodelos_policy_default.so", target.display());
    let output = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["build", "--release", "--target", "x86_64-unknown-linux-gnu"])
        .arg("--manifest-path")
        .arg(os.join("policy-default/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        // A policy uses its own host flags and aborts on panic. Discard the prebuilt
        // core's unwind metadata instead of importing an unwinder into the object.
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTC_BOOTSTRAP", "1")
        .env("RUSTFLAGS", format!("-C link-arg=-nostartfiles -C link-arg=-Wl,--exclude-libs=ALL -C link-arg=-T{}/policy.ld", os.display()))
        .output()
        .expect("cargo builds the default policy");
    assert!(
        output.status.success(),
        "the default policy builds: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
