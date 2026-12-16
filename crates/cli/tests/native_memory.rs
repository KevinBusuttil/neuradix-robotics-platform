//! Peak memory of the commands that load a native recording (M02.08).
//!
//! A regular file longer than the native byte cap must be refused from its
//! size, before it is read, by `record inspect`, `replay run`, `record export`,
//! `explain command`, `studio timeline`, `studio series` and `record migrate`.
//! Before M02.08 the first six read such a file whole (about 260 MiB peak for
//! `record inspect` on this file in a release build).
//!
//! Peak memory is the children's `ru_maxrss`, the largest peak of any child
//! this process has waited for. It only grows, so the runs go from the
//! cheapest expected peak upwards, and the whole check is one test so no other
//! test's children are counted.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

use neuradix_record::{Channel, NativeReadLimits, NativeRecordWriter, RecordingManifest};
use neuradix_testkit::cli_output::ParsedEnvelope;
use neuradix_time::{ClockDomain, Timestamp};
use nix::sys::resource::{UsageWho, getrusage};

/// Ceiling for a refusal or a small recording, in KiB: a quarter of the 256
/// MiB a whole read of the refused file would need.
const SMALL_PEAK_KIB: i64 = 64 << 10;

fn children_peak_kib() -> i64 {
    getrusage(UsageWho::RUSAGE_CHILDREN).unwrap().max_rss()
}

fn neuradix(args: &[String]) -> (ParsedEnvelope, i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_neuradix"))
        .args(args)
        .output()
        .expect("neuradix binary should run");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let envelope = ParsedEnvelope::parse(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}"));
    (envelope, output.status.code().unwrap_or(-1), stdout)
}

fn commands(file: &Path, out: &Path) -> Vec<Vec<String>> {
    let file = file.display().to_string();
    let out = out.display().to_string();
    let words: Vec<Vec<&str>> = vec![
        vec!["record", "inspect", &file],
        vec!["replay", "run", &file],
        vec!["record", "export", &file, "--out", &out],
        vec!["explain", "command", &file, "--at", "0"],
        vec!["studio", "timeline", &file],
        vec![
            "studio",
            "series",
            &file,
            "--field",
            "requested",
            "--channel",
            "0",
        ],
    ];
    words
        .into_iter()
        .map(|w| {
            ["-o", "json"]
                .into_iter()
                .chain(w)
                .map(str::to_owned)
                .collect()
        })
        .collect()
}

#[test]
fn oversized_native_files_are_refused_within_a_small_budget() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("native-memory-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // A sparse file one byte over the default cap, with a native header.
    let big = dir.join("big.nrec");
    let file = std::fs::File::create(&big).unwrap();
    file.set_len(NativeReadLimits::DEFAULT_MAX_BYTES + 1)
        .unwrap();
    drop(file);
    let mut header = std::fs::OpenOptions::new().write(true).open(&big).unwrap();
    std::io::Write::write_all(&mut header, b"NRXREC\x01").unwrap();
    drop(header);
    let out = dir.join("never.mcap");
    let refusal = format!(
        "invalid recording `{}`: native recording input bytes limit exceeded (268435456)",
        big.display()
    );

    let mut runs = commands(&big, &out);
    runs.push(
        [
            "-o",
            "json",
            "record",
            "migrate",
            &big.display().to_string(),
            "--provenance",
            &dir.join("absent.json").display().to_string(),
            "--out",
            &dir.join("never.nrec").display().to_string(),
        ]
        .map(str::to_owned)
        .to_vec(),
    );
    for args in &runs {
        let (envelope, code, stdout) = neuradix(args);
        assert_eq!(code, 1, "{args:?}: {stdout}");
        assert_eq!(envelope.errors, vec![refusal.clone()], "{args:?}");
        let peak = children_peak_kib();
        eprintln!("{} {}: children's peak so far {peak} KiB", args[2], args[3]);
        assert!(
            peak < SMALL_PEAK_KIB,
            "{args:?}: children's peak {peak} KiB, want < {SMALL_PEAK_KIB} KiB"
        );
    }
    assert!(!out.exists());

    // A small valid recording succeeds in all six within the same budget.
    let manifest = RecordingManifest::builder("native-memory")
        .channel(Channel {
            id: 0,
            name: neuradix_safety::LINEAGE_CHANNEL.to_owned(),
            schema_id: "application/vnd.neuradix.command-lineage+json".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let mut w = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    let lineage = neuradix_safety::CommandLineage {
        command_metadata: None,
        trace: 0,
        at_nanos: 0,
        clock_domain: "monotonic".to_owned(),
        origin: neuradix_safety::LineageOrigin::new("navigation/depth", "depth", "m", 1.0),
        holder: "controller".to_owned(),
        capability: "propulsion/thrust".to_owned(),
        requested: 0.5,
        outcome: "accepted".to_owned(),
        applied: 0.5,
        acted_rules: Vec::new(),
        reject_reason: None,
    };
    w.write_record(
        0,
        0,
        Timestamp::new(ClockDomain::Monotonic, 0),
        &lineage.to_json_bytes(),
    )
    .unwrap();
    let small = dir.join("small.nrec");
    std::fs::write(&small, w.finish().unwrap()).unwrap();
    for args in commands(&small, &out) {
        let (envelope, code, stdout) = neuradix(&args);
        assert_eq!(code, 0, "{args:?}: {stdout}");
        assert_eq!(envelope.status, "success");
        let peak = children_peak_kib();
        eprintln!("{} {}: children's peak so far {peak} KiB", args[2], args[3]);
        assert!(
            peak < SMALL_PEAK_KIB,
            "{args:?}: children's peak {peak} KiB"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
