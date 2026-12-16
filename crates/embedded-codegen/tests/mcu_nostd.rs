//! Bare-metal build gate for the generated `no_std` codec and its device
//! vector harness. Run with:
//! cargo test -p neuradix-embedded-codegen --test mcu_nostd -- --ignored --nocapture
//! CI runs it in the MCU job, which installs the targets. A cross-build shows
//! that the code compiles for each target; it does not execute on a board.

mod common;

use std::process::Command;

use neuradix_embedded_codegen::{DeviceVectorSet, generate_nostd_rust, rust_device_harness};

use common::{TempDir, success, tiny, tiny_vector_file};

const TARGETS: &[&str] = &[
    "thumbv6m-none-eabi",
    "thumbv7em-none-eabihf",
    "riscv32imc-unknown-none-elf",
];

fn require_target(target: &str) {
    let output = success(
        Command::new("rustc")
            .args(["--print", "target-libdir", "--target", target])
            .output()
            .unwrap(),
    );
    let libdir = String::from_utf8(output.stdout).unwrap();
    let has_core = std::fs::read_dir(libdir.trim()).is_ok_and(|entries| {
        entries
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with("libcore-"))
    });
    assert!(
        has_core,
        "required target missing: rustup target add {target}"
    );
}

#[test]
#[ignore = "requires the bare-metal Rust targets; mandatory in the MCU CI job"]
fn generated_codec_and_device_harness_build_for_bare_metal_targets() {
    let contract = tiny();
    let set = DeviceVectorSet::parse(&tiny_vector_file()).unwrap();
    let dir = TempDir::new("mcu-nostd");
    std::fs::write(
        dir.0.join("tiny.rs"),
        generate_nostd_rust(&contract).unwrap().code,
    )
    .unwrap();
    std::fs::write(
        dir.0.join("harness.rs"),
        rust_device_harness(&contract, &set).unwrap(),
    )
    .unwrap();
    let lib = dir.0.join("lib.rs");
    std::fs::write(
        &lib,
        "#![no_std]\n\
         pub mod codec { include!(\"tiny.rs\"); }\n\
         pub mod nrxv { include!(\"harness.rs\"); }\n",
    )
    .unwrap();
    let version = success(Command::new("rustc").arg("--version").output().unwrap());
    let version = String::from_utf8(version.stdout).unwrap().trim().to_owned();
    for target in TARGETS {
        require_target(target);
        let out = dir.0.join(target);
        std::fs::create_dir(&out).unwrap();
        success(
            Command::new("rustc")
                .args([
                    "--edition=2024",
                    "--crate-type=lib",
                    "--crate-name=nrxv_device",
                ])
                .args(["-Dwarnings", "-Copt-level=s", "--target", target])
                .arg(&lib)
                .arg("--out-dir")
                .arg(&out)
                .output()
                .unwrap(),
        );
        assert!(out.join("libnrxv_device.rlib").is_file(), "{target}");
    }
    let evidence = serde_json::json!({
        "rustc": version,
        "targets": TARGETS,
        "set_digest": set.digest,
        "wire_id": set.wire_id,
        "result": "cross-build only; not executed",
    });
    println!("NRXV_NOSTD_EVIDENCE={evidence}");
}
