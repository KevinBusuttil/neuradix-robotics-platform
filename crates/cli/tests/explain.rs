//! End-to-end tests for `neuradix explain command`.

use std::process::Command;

use neuradix_record::{Channel, NativeRecordWriter, RecordingManifest};
use neuradix_safety::{CommandLineage, LINEAGE_CHANNEL, LineageOrigin};
use neuradix_testkit::cli_output::ParsedEnvelope;
use neuradix_time::{ClockDomain, Timestamp};

fn run(args: &[&str]) -> (String, i32) {
    let output = Command::new(env!("CARGO_BIN_EXE_neuradix"))
        .args(args)
        .output()
        .expect("neuradix binary should run");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        output.status.code().unwrap_or(-1),
    )
}

fn entry(
    trace: u64,
    at_nanos: i128,
    outcome: &str,
    applied: f64,
    reject: Option<&str>,
) -> CommandLineage {
    CommandLineage {
        command_metadata: None,
        trace,
        at_nanos,
        clock_domain: "monotonic".to_owned(),
        origin: LineageOrigin::new("navigation/vehicle-depth", "depth", "m", 12.0),
        holder: "depth-controller".to_owned(),
        capability: "propulsion/vertical-thrust".to_owned(),
        requested: 1.0,
        outcome: outcome.to_owned(),
        applied,
        acted_rules: Vec::new(),
        reject_reason: reject.map(str::to_owned),
    }
}

/// Write a lineage recording with an accepted command at 100 and a rejected one at 200.
fn write_lineage(name: &str, with_lineage: bool) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(name);
    let channel_name = if with_lineage {
        LINEAGE_CHANNEL
    } else {
        "other/channel"
    };
    let manifest = RecordingManifest::builder("explain-test")
        .channel(Channel {
            id: 0,
            name: channel_name.to_owned(),
            schema_id: "application/vnd.neuradix.command-lineage+json".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let mut writer = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    let entries = [
        entry(0, 100, "accepted", 1.0, None),
        entry(
            1,
            200,
            "rejected",
            0.0,
            Some("authority denied: authority lease has expired"),
        ),
    ];
    for e in &entries {
        writer
            .write_record(
                0,
                e.trace,
                Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
                &e.to_json_bytes(),
            )
            .unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap()).unwrap();
    path
}

#[test]
fn explains_the_nearest_command() {
    let path = write_lineage("neuradix-explain-ok.nrec", true);
    let (stdout, code) = run(&[
        "-o",
        "json",
        "explain",
        "command",
        path.to_str().unwrap(),
        "--at",
        "110",
    ]);
    assert_eq!(code, 0);
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    env.assert_command("explain.command").assert_success();
    // Nearest to 110 is the accepted command at 100.
    let command = env.data_field("command").unwrap();
    assert_eq!(command.get("outcome").unwrap(), "accepted");
    assert_eq!(command.get("atNanos").unwrap(), 100);
    // The full four-stage chain is present.
    assert_eq!(
        env.data_field("lineage").unwrap().as_array().unwrap().len(),
        4
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn selects_the_rejected_command_when_nearer() {
    let path = write_lineage("neuradix-explain-rej.nrec", true);
    let (stdout, code) = run(&[
        "-o",
        "json",
        "explain",
        "command",
        path.to_str().unwrap(),
        "--at",
        "210",
    ]);
    assert_eq!(code, 0);
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    let command = env.data_field("command").unwrap();
    assert_eq!(command.get("outcome").unwrap(), "rejected");
    assert_eq!(command.get("atNanos").unwrap(), 200);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn recording_without_lineage_fails() {
    let path = write_lineage("neuradix-explain-none.nrec", false);
    let (_stdout, code) = run(&["explain", "command", path.to_str().unwrap(), "--at", "100"]);
    assert_eq!(code, 1, "a recording with no lineage channel must fail");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn non_finite_lineage_remains_auditable_and_cannot_poison_numeric_series() {
    let path = std::env::temp_dir().join("neuradix-explain-nonfinite.nrec");
    let manifest = RecordingManifest::builder("nonfinite-test")
        .channel(Channel {
            id: 0,
            name: LINEAGE_CHANNEL.to_owned(),
            schema_id: "lineage".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let mut writer = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    for (i, value) in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
        .into_iter()
        .enumerate()
    {
        let mut e = entry(
            i as u64,
            i as i128,
            "rejected",
            0.0,
            Some("NonFiniteCommand"),
        );
        e.requested = value;
        writer
            .write_record(
                0,
                e.trace,
                Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
                &e.to_json_bytes(),
            )
            .unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap()).unwrap();
    for (at, marker) in [("0", "NaN"), ("1", "Infinity"), ("2", "-Infinity")] {
        let (stdout, code) = run(&[
            "-o",
            "json",
            "explain",
            "command",
            path.to_str().unwrap(),
            "--at",
            at,
        ]);
        assert_eq!(code, 0);
        let env = ParsedEnvelope::parse(&stdout).unwrap();
        assert_eq!(env.data_field("lineage").unwrap()[1]["requested"], marker);
    }
    let (stdout, code) = run(&[
        "-o",
        "json",
        "studio",
        "series",
        path.to_str().unwrap(),
        "--field",
        "requested",
    ]);
    assert_eq!(code, 1);
    assert!(stdout.contains("non-finite"));
    let (stdout, code) = run(&[
        "-o",
        "json",
        "studio",
        "series",
        path.to_str().unwrap(),
        "--field",
        "applied",
    ]);
    assert_eq!(code, 0);
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    assert_eq!(env.data_field("count").unwrap(), 3);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn extreme_instants_do_not_overflow_the_distance() {
    // A lineage at the earliest instant is further from 5 than i128 can hold,
    // so the distance must not be computed by subtraction. (The chosen
    // lineage and `--at` stay within 64 bits, which the JSON report needs;
    // see `instants_the_report_cannot_hold_are_refused_without_a_panic`.)
    let path = std::env::temp_dir().join(format!(
        "neuradix-explain-extreme-{}.nrec",
        std::process::id()
    ));
    let manifest = RecordingManifest::builder("explain-extreme")
        .channel(Channel {
            id: 0,
            name: LINEAGE_CHANNEL.to_owned(),
            schema_id: "lineage".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let mut writer = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    for (trace, at) in [(0, i128::MIN), (1, 0)] {
        let e = entry(trace, at, "accepted", 1.0, None);
        writer
            .write_record(
                0,
                trace,
                Timestamp::new(ClockDomain::Monotonic, at),
                &e.to_json_bytes(),
            )
            .unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap()).unwrap();
    let (stdout, code) = run(&[
        "-o",
        "json",
        "explain",
        "command",
        path.to_str().unwrap(),
        "--at",
        "5",
    ]);
    assert_eq!(code, 0, "{stdout}");
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    // The nearer of the two is the one at 0.
    assert_eq!(env.data_field("command").unwrap()["trace"], 1);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn equally_close_commands_resolve_to_the_first_listed_lineage_channel() {
    // Two lineage channels, 3 listed before 1 (and 3 listed again). Equally
    // close records on both resolve to channel 3's, whichever was recorded
    // first, and a repeated listing changes nothing.
    let path = std::env::temp_dir().join(format!(
        "neuradix-explain-channels-{}.nrec",
        std::process::id()
    ));
    let lineage = |id: u16| Channel {
        id,
        name: LINEAGE_CHANNEL.to_owned(),
        schema_id: "lineage".to_owned(),
        clock_domain: "monotonic".to_owned(),
        wire: None,
    };
    let manifest = RecordingManifest::builder("explain-channels")
        .channel(lineage(3))
        .channel(lineage(1))
        .channel(lineage(3))
        .build();
    let mut writer = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    for (channel, trace, at) in [(1u16, 10u64, 100i128), (3, 30, 110), (1, 11, 300)] {
        let e = entry(trace, at, "accepted", 1.0, None);
        writer
            .write_record(
                channel,
                trace,
                Timestamp::new(ClockDomain::Monotonic, at),
                &e.to_json_bytes(),
            )
            .unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap()).unwrap();
    let trace_at = |at: &str| {
        let (stdout, code) = run(&[
            "-o",
            "json",
            "explain",
            "command",
            path.to_str().unwrap(),
            "--at",
            at,
        ]);
        assert_eq!(code, 0, "{stdout}");
        ParsedEnvelope::parse(&stdout)
            .unwrap()
            .data_field("command")
            .unwrap()["trace"]
            .clone()
    };
    assert_eq!(trace_at("105"), 30); // 5 from both; channel 3 is listed first
    assert_eq!(trace_at("101"), 10);
    assert_eq!(trace_at("400"), 11);
    let _ = std::fs::remove_file(&path);
}

/// Write a recording whose lineage channels are listed in `listed` order and
/// whose records are `(channel, trace, at, payload)`; `None` writes a valid
/// lineage payload.
fn write_records(
    name: &str,
    listed: &[u16],
    records: &[(u16, u64, i128, Option<&[u8]>)],
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "neuradix-explain-{name}-{}.nrec",
        std::process::id()
    ));
    let mut builder = RecordingManifest::builder("explain-records");
    for &id in listed {
        builder = builder.channel(Channel {
            id,
            name: LINEAGE_CHANNEL.to_owned(),
            schema_id: "lineage".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        });
    }
    let mut writer = NativeRecordWriter::new(Vec::new(), &builder.build()).unwrap();
    for &(channel, trace, at, payload) in records {
        let valid = entry(trace, at, "accepted", 1.0, None).to_json_bytes();
        writer
            .write_record(
                channel,
                trace,
                Timestamp::new(ClockDomain::Monotonic, at),
                payload.unwrap_or(&valid),
            )
            .unwrap();
    }
    std::fs::write(&path, writer.finish().unwrap()).unwrap();
    path
}

fn explain_at(path: &std::path::Path, at: &str) -> (String, i32) {
    // `--at=` so that a negative instant is not read as a flag.
    run(&[
        "-o",
        "json",
        "explain",
        "command",
        path.to_str().unwrap(),
        &format!("--at={at}"),
    ])
}

#[test]
fn a_corrupt_lineage_record_is_reported_even_when_it_would_not_be_chosen() {
    // Channel 3 is listed before 1 (and again after it). The record nearest
    // `--at` is valid and on channel 3; a far one on channel 1 is not JSON.
    let want = format!(
        "corrupt command-lineage record: {}",
        CommandLineage::from_json_bytes(b"not json").unwrap_err()
    );
    let path = write_records(
        "corrupt",
        &[3, 1, 3],
        &[(1, 10, 1_000, Some(b"not json")), (3, 30, 100, None)],
    );
    for at in ["100", "1000"] {
        let (stdout, code) = explain_at(&path, at);
        assert_eq!(code, 1, "{stdout}");
        let env = ParsedEnvelope::parse(&stdout).unwrap();
        assert_eq!(env.status, "failure");
        assert_eq!(env.errors, std::slice::from_ref(&want), "{stdout}");
        assert!(env.data.is_null());
    }
    let _ = std::fs::remove_file(&path);
}

/// The range of instants the report can hold, as its errors state it.
const RANGE: &str = "instants must be between -9223372036854775808 and 18446744073709551615 ns";

#[test]
fn instants_the_report_cannot_hold_are_refused_without_a_panic() {
    // The report holds instants as JSON numbers, signed or unsigned 64-bit.
    let min = i128::from(i64::MIN);
    let max = i128::from(u64::MAX);
    let path = write_records(
        "range",
        &[0],
        &[
            (0, 0, min, None),
            (0, 1, 0, None),
            (0, 2, max, None),
            (0, 3, 1 << 100, None),
        ],
    );
    // `--at` and a chosen record at either end of the range are reported
    // exactly; the record at 2^100 is never the nearest, so it does not matter.
    for (at, trace) in [(min, 0), (max, 2)] {
        let (stdout, code) = explain_at(&path, &at.to_string());
        assert_eq!(code, 0, "{stdout}");
        let env = ParsedEnvelope::parse(&stdout).unwrap();
        assert_eq!(
            env.data_field("requestedAtNanos").unwrap().to_string(),
            at.to_string()
        );
        let command = env.data_field("command").unwrap();
        assert_eq!(command["trace"], trace);
        assert_eq!(command["atNanos"].to_string(), at.to_string());
    }
    // `--at` one past either end, or at the ends of i128, is a usage error
    // once a record is chosen.
    for at in [min - 1, max + 1, i128::MIN, i128::MAX] {
        let (stdout, code) = explain_at(&path, &at.to_string());
        assert_eq!(code, 2, "--at={at}: {stdout}");
        let env = ParsedEnvelope::parse(&stdout).unwrap();
        assert!(env.data.is_null());
        assert_eq!(
            env.errors,
            [format!("`--at` {at} ns cannot be reported: {RANGE}")]
        );
    }
    // A chosen record one past either end, or at the ends of i128, is an error.
    for at in [min - 1, max + 1, i128::MIN, i128::MAX, 1 << 100] {
        let only = write_records("range-only", &[0], &[(0, 9, at, None)]);
        let (stdout, code) = explain_at(&only, "0");
        assert_eq!(code, 1, "record at {at}: {stdout}");
        let env = ParsedEnvelope::parse(&stdout).unwrap();
        assert!(env.data.is_null());
        assert_eq!(
            env.errors,
            [format!(
                "command-lineage record at {at} ns cannot be reported: {RANGE}"
            )]
        );
        let _ = std::fs::remove_file(&only);
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn an_unreportable_at_keeps_every_earlier_error() {
    // Only the report step checks `--at`, so a recording that fails earlier
    // fails as it always did, whatever `--at` is.
    let far = (i128::from(u64::MAX) + 1).to_string();
    let missing = std::env::temp_dir().join(format!(
        "neuradix-explain-missing-{}.nrec",
        std::process::id()
    ));
    let (stdout, code) = explain_at(&missing, &far);
    assert_eq!(code, 1, "{stdout}");
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    assert!(
        env.errors[0].starts_with(&format!(
            "could not read recording `{}`: ",
            missing.display()
        )),
        "{stdout}"
    );

    let none = write_lineage("neuradix-explain-none-far.nrec", false);
    let (stdout, code) = explain_at(&none, &far);
    assert_eq!(code, 1, "{stdout}");
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    assert_eq!(
        env.errors,
        [format!(
            "recording `{}` contains no command lineage (channel `{LINEAGE_CHANNEL}`)",
            none.display()
        )]
    );
    let _ = std::fs::remove_file(&none);

    let corrupt = write_records("corrupt-far", &[0], &[(0, 1, 5, Some(b"not json"))]);
    let (stdout, code) = explain_at(&corrupt, &far);
    assert_eq!(code, 1, "{stdout}");
    let env = ParsedEnvelope::parse(&stdout).unwrap();
    assert!(
        env.errors[0].starts_with("corrupt command-lineage record: "),
        "{stdout}"
    );
    let _ = std::fs::remove_file(&corrupt);
}
