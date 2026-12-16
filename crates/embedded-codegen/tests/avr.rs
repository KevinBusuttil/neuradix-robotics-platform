//! Explicit AVR toolchain gate. Run with:
//! cargo test -p neuradix-embedded-codegen --test avr -- --ignored --nocapture
//! CI runs this gate after installing gcc-avr and avr-libc. The ignored tests
//! compile and link for ATmega328P; they do not claim execution on physical
//! hardware. One test checks the soft-float symbol scan's logic and needs no
//! AVR tool, so it runs with the ordinary suite.
//! Static image sizes are measured from the linked ELF. Stack figures are
//! compiler estimates (`-fstack-usage`), not measured board stack. Physical
//! vector results need an approved board run (M04.07) and are not produced here.

mod common;

use std::process::Command;

use neuradix_contracts::{Field, PrimitiveType};
use neuradix_embedded_codegen::{
    CppTarget, DeviceVectorSet, cpp_conformance_main, cpp_device_harness, generate_cpp,
    generate_cpp_for_target, golden_vectors,
};

use common::{TempDir, depth, require_compiler, success, tiny, tiny_vector_file};

const AVR_FLAGS: &[&str] = &[
    "-mmcu=atmega328p",
    "-std=gnu++11",
    "-Os",
    "-Wall",
    "-Wextra",
    "-Werror",
    "-ffunction-sections",
    "-fdata-sections",
    "-fno-exceptions",
    "-fno-rtti",
];

#[test]
#[ignore = "requires gcc-avr and avr-libc; mandatory in the AVR CI job"]
fn avr_compiles_and_links_supported_scalars_within_uno_memory() {
    let compiler = require_compiler(&["avr-g++"]);
    let dir = TempDir::new("avr-supported");
    let contract = tiny();
    let header = generate_cpp_for_target(&contract, CppTarget::AvrUno).unwrap();
    let harness = cpp_conformance_main(&contract, &golden_vectors(&contract).unwrap()).unwrap();
    std::fs::write(dir.0.join("tiny_telemetry.h"), header.code).unwrap();
    let source = dir.0.join("main.cpp");
    let elf = dir.0.join("conformance.elf");
    std::fs::write(&source, harness).unwrap();
    success(
        Command::new(compiler)
            .args(AVR_FLAGS)
            .arg(source)
            .arg("-Wl,--gc-sections")
            .arg("-o")
            .arg(&elf)
            .output()
            .unwrap(),
    );
    let size = success(Command::new("avr-size").arg(&elf).output().unwrap());
    let output = String::from_utf8(size.stdout).unwrap();
    println!("AVR conformance harness (compile/link only):\n{output}");
    let sizes: Vec<usize> = output
        .lines()
        .nth(1)
        .unwrap()
        .split_whitespace()
        .take(3)
        .map(|v| v.parse().unwrap())
        .collect();
    assert_eq!(sizes.len(), 3);
    assert!(
        sizes[0] + sizes[1] <= 32_256,
        "exceeds Uno application flash"
    );
    assert!(sizes[1] + sizes[2] <= 2_048, "exceeds Uno static SRAM");
    // Static sections exclude the stack; board runtime headroom remains a HIL gate.
}

/// Soft-float routines from libgcc and avr-libc. The codec moves floats as
/// octets, so none of them may be linked into a vector harness.
const SOFT_FLOAT: &[&str] = &[
    "__addsf3",
    "__subsf3",
    "__mulsf3",
    "__divsf3",
    "__cmpsf2",
    "__unordsf2",
    "__eqsf2",
    "__nesf2",
    "__ltsf2",
    "__lesf2",
    "__gtsf2",
    "__gesf2",
    "__fixsfsi",
    "__fixunssfsi",
    "__fixsfdi",
    "__fixunssfdi",
    "__floatsisf",
    "__floatunsisf",
    "__floatdisf",
    "__floatundisf",
    "__extendsfdf2",
    "__truncdfsf2",
];

fn first_line(program: &str, args: &[&str]) -> String {
    let output = success(Command::new(program).args(args).output().unwrap());
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn avr_libc_version(dir: &TempDir) -> String {
    let probe = dir.0.join("libc-version.c");
    std::fs::write(
        &probe,
        "#include <avr/version.h>\nNRXV_LIBC __AVR_LIBC_VERSION_STRING__\n",
    )
    .unwrap();
    let output = success(
        Command::new("avr-gcc")
            .args(["-mmcu=atmega328p", "-E", "-P"])
            .arg(&probe)
            .output()
            .unwrap(),
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("NRXV_LIBC "))
        .unwrap()
        .trim_matches('"')
        .to_owned()
}

#[test]
#[ignore = "requires gcc-avr and avr-libc; mandatory in the AVR CI job"]
fn avr_compiles_independent_device_vector_harness_within_uno_memory() {
    let compiler = require_compiler(&["avr-g++"]);
    let dir = TempDir::new("avr-device-vectors");
    let contract = tiny();
    let set = DeviceVectorSet::parse(&tiny_vector_file()).unwrap();
    let header = generate_cpp_for_target(&contract, CppTarget::AvrUno).unwrap();
    std::fs::write(dir.0.join("tiny_telemetry.h"), header.code).unwrap();
    std::fs::write(
        dir.0.join("harness.cpp"),
        cpp_device_harness(&contract, &set).unwrap(),
    )
    .unwrap();
    // A stub sink stands in for Serial: it keeps every reported octet live
    // without pulling in the Arduino core, which M04.05 owns.
    std::fs::write(
        dir.0.join("main.cpp"),
        "#include <stdint.h>\n\
         extern \"C\" unsigned long nrxv_run(void);\n\
         volatile uint8_t nrxv_sink;\n\
         extern \"C\" void nrxv_line(const char* line) {\n\
           while (*line) nrxv_sink = (uint8_t)*line++;\n\
           nrxv_sink = '\\n';\n\
         }\n\
         int main() { nrxv_run(); for (;;) {} }\n",
    )
    .unwrap();
    let elf = dir.0.join("device-vectors.elf");
    success(
        Command::new(&compiler)
            .current_dir(&dir.0)
            .args(AVR_FLAGS)
            .arg("-fstack-usage")
            .args(["harness.cpp", "main.cpp"])
            .arg("-Wl,--gc-sections")
            .arg("-o")
            .arg(&elf)
            .output()
            .unwrap(),
    );

    let size = success(Command::new("avr-size").arg(&elf).output().unwrap());
    let size = String::from_utf8(size.stdout).unwrap();
    let sizes: Vec<usize> = size
        .lines()
        .nth(1)
        .unwrap()
        .split_whitespace()
        .take(3)
        .map(|v| v.parse().unwrap())
        .collect();
    let (text, data, bss) = (sizes[0], sizes[1], sizes[2]);
    assert!(text + data <= 32_256, "exceeds Uno application flash");

    // Estimated stack: the sum of every frame -fstack-usage reports for the
    // code compiled here. On AVR each figure already includes the function's
    // two-octet return address. A call chain that uses each frame at most once
    // stays within the sum, but linked libgcc and avr-libc routines (64-bit
    // shifts, 32-bit division) are not compiled here and are not counted, and
    // nothing here checks the call graph. It is an estimate, not a bound.
    let mut frames = Vec::new();
    for entry in std::fs::read_dir(&dir.0).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "su") {
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                let columns: Vec<&str> = line.split('\t').collect();
                assert_eq!(columns.len(), 3, "unexpected stack-usage line: {line}");
                assert_eq!(
                    columns[2], "static",
                    "a dynamic frame invalidates the estimate: {line}"
                );
                let function = columns[0].rsplit(':').next().unwrap().to_owned();
                frames.push((function, columns[1].parse::<usize>().unwrap()));
            }
        }
    }
    assert!(
        frames.iter().any(|(f, _)| f.contains("nrxv_run")),
        "no stack-usage record for the harness: {frames:?}"
    );
    let frame_sum: usize = frames.iter().map(|(_, bytes)| bytes).sum();
    assert!(
        data + bss + frame_sum <= 2_048,
        "static SRAM {data}+{bss} plus estimated stack {frame_sum} exceeds the Uno's 2048"
    );

    let symbols = success(Command::new("avr-nm").arg(&elf).output().unwrap());
    let symbols = String::from_utf8(symbols.stdout).unwrap();
    let linked = soft_float_symbols(&symbols).unwrap_or_else(|blind| panic!("{blind}"));
    assert!(
        linked.is_empty(),
        "soft-float routines {linked:?} linked; floats must move as octets"
    );

    let evidence = serde_json::json!({
        "avr_gxx": first_line(&compiler, &["--version"]),
        "avr_libc": avr_libc_version(&dir),
        "avr_size": first_line("avr-size", &["--version"]),
        "mcu": "atmega328p",
        "flags": AVR_FLAGS,
        "set_digest": set.digest,
        "wire_id": set.wire_id,
        "static_image_measured": { "text": text, "data": data, "bss": bss },
        "stack_estimated": { "frame_sum": frame_sum, "frames": frames.len(), "method": "sum of -fstack-usage static frames compiled here, each including its return address; linked libgcc and avr-libc routines not counted; call graph not checked" },
        "stack_measured": "not-run",
        "physical_vectors": "not-run",
    });
    println!("AVR device vector harness (compile/link only):\n{size}");
    println!("NRXV_AVR_EVIDENCE={evidence}");
}

/// Symbols a linked device-vector harness always has. An `avr-nm` listing
/// without them is stripped or empty, and scanning it would pass blind.
const HARNESS_SYMBOLS: &[&str] = &["main", "nrxv_run", "nrxv_line"];

/// The soft-float routines an `avr-nm` listing names, or an error when the
/// listing lacks the harness's own symbols.
fn soft_float_symbols(listing: &str) -> Result<Vec<&str>, String> {
    let names: Vec<&str> = listing
        .lines()
        .map(|line| line.split_whitespace().last().unwrap_or_default())
        .collect();
    for required in HARNESS_SYMBOLS {
        if !names.contains(required) {
            return Err(format!(
                "avr-nm does not list `{required}`; the soft-float scan would be blind"
            ));
        }
    }
    Ok(names
        .into_iter()
        .filter(|name| SOFT_FLOAT.contains(name) || name.starts_with("__fp_"))
        .collect())
}

#[test]
fn soft_float_scan_refuses_blind_listings() {
    // What avr-nm prints for a stripped ELF: nothing on stdout.
    assert!(soft_float_symbols("").unwrap_err().contains("`main`"));
    let partial = "00000068 T main\n";
    assert!(
        soft_float_symbols(partial)
            .unwrap_err()
            .contains("`nrxv_run`")
    );
    let clean = "00000068 T main\n0000011a T nrxv_run\n000000c4 T nrxv_line\n\
                 00000d32 T __lshrdi3\n";
    assert_eq!(soft_float_symbols(clean).unwrap(), Vec::<&str>::new());
    let soft = format!("{clean}00000e10 T __addsf3\n00000e80 t __fp_split3\n");
    assert_eq!(
        soft_float_symbols(&soft).unwrap(),
        ["__addsf3", "__fp_split3"]
    );
}

fn assert_single_binary64_rejection(contract: &neuradix_contracts::Contract, label: &str) {
    let compiler = require_compiler(&["avr-g++"]);
    let dir = TempDir::new(label);
    let header = generate_cpp(contract).unwrap();
    let guard = "Neuradix float64 requires IEEE-754 binary64; unsupported target ABI";
    let guard_line = header
        .code
        .lines()
        .position(|line| line.contains(guard))
        .expect("portable header carries the binary64 guard")
        + 1;
    let header_file = format!("{}.h", header.header_name);
    std::fs::write(dir.0.join(&header_file), &header.code).unwrap();
    let source = dir.0.join("main.cpp");
    std::fs::write(
        &source,
        format!("#include \"{header_file}\"\nint main() {{ return 0; }}\n"),
    )
    .unwrap();
    let output = Command::new(compiler)
        .args(AVR_FLAGS)
        .arg("-c")
        .arg(source)
        .arg("-o")
        .arg(dir.0.join("main.o"))
        .output()
        .unwrap();
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "AVR must not compile binary64 memcpy code"
    );
    let errors: Vec<&str> = diagnostic
        .lines()
        .filter(|line| line.contains(" error: "))
        .collect();
    assert_eq!(
        errors.len(),
        1,
        "the binary64 guard must be the only cause:\n{diagnostic}"
    );
    let expected_site = format!("{header_file}:{guard_line}:");
    assert!(
        errors[0].contains(&expected_site)
            && errors[0].contains(&format!("static assertion failed: {guard}")),
        "wrong failure; expected the target ABI guard at {expected_site}:\n{diagnostic}"
    );
    println!("Expected AVR binary64 rejection ({label}):\n{diagnostic}");
}

#[test]
#[ignore = "requires gcc-avr and avr-libc; mandatory in the AVR CI job"]
fn avr_rejects_portable_binary64_header_with_explicit_diagnostic() {
    assert_single_binary64_rejection(&depth(), "avr-binary64");
    // A mixed contract: binary32 and integers alone would build, so the one
    // error must still be the binary64 guard, not a later width failure.
    let mut mixed = tiny();
    mixed.spec.payload.fields.push(Field {
        name: "f_wide".to_owned(),
        ty: PrimitiveType::Float64,
        unit: None,
    });
    assert_single_binary64_rejection(&mixed, "avr-binary64-mixed");
}
