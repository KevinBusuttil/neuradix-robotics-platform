//! Peak memory of the UI queries over MCAP at the CLI's default import limits
//! (M02.09, WP-A06).
//!
//! The commands that load MCAP (`record inspect`, `replay run`, `explain
//! command`, `studio timeline`, `studio series` and `record export`) all use
//! `McapImportLimits::default()`, whose 64 MiB retained-bytes cap is what
//! bounds them. A Neuradix-profile file just under that cap succeeds in every
//! command and one just over it is refused by every command. Each outcome's
//! peak is checked against a budget declared here before measurement:
//!
//! - a refusal: 96 MiB, the retained cap plus the parser's record and chunk
//!   scratch (4 + 8 MiB) and the process itself;
//! - a success: 256 MiB, the retained archive, its legacy projection (payloads
//!   move, not copy) and each command's report;
//! - `studio series`: 512 MiB, because its report holds every point, about
//!   1.2 KiB each (WP-A06-Bounded-Native-Read.md, residuals).
//!
//! Each run's peak is its own, from GNU `time` (`%M`), which forks the CLI
//! from its own small process: a child's `ru_maxrss` read from here would
//! start at this test's own high-water mark, which `exec` passes on. A missing
//! `/usr/bin/time` fails the test.
//!
//! The address-space sweep then runs the same commands under `ulimit -v`. A
//! capped run must either succeed with exactly the uncapped output or refuse
//! with "out of memory"; a failed export must leave its destination as it
//! was, with no partial file beside it. The one accepted exception is
//! `studio series`, whose report is built after loading with allocations that
//! cannot fail explicitly: under a cap at which `studio timeline`, the same
//! loader with a small report, succeeded, it may abort (SIGABRT), writing
//! nothing. That residual is documented in
//! WP-A06-MCAP-Exchange-Qualification.md. Every outcome is printed.
#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use neuradix_record::{
    Channel, McapArchive, McapImportLimits, McapWriter, RecordError, RecordingManifest,
};
use neuradix_safety::{CommandLineage, LINEAGE_CHANNEL, LineageOrigin};
use neuradix_testkit::cli_output::ParsedEnvelope;
use neuradix_time::{ClockDomain, Timestamp};

const REFUSAL_PEAK_KIB: i64 = 96 << 10;
const SUCCESS_PEAK_KIB: i64 = 256 << 10;
const SERIES_PEAK_KIB: i64 = 512 << 10;
const RETAINED_CAP: u64 = 64 << 20;

/// Run the CLI uncapped under GNU `time`; returns the exit code, stdout and
/// the run's own peak resident memory in KiB.
fn measured(args: &[String], dir: &Path) -> (i32, String, i64) {
    let report = dir.join("peak.txt");
    let output = Command::new("/usr/bin/time")
        .arg("-f")
        .arg("%M")
        .arg("-o")
        .arg(&report)
        .arg(env!("CARGO_BIN_EXE_neuradix"))
        .args(args)
        .output()
        .expect("GNU time at /usr/bin/time measures each run");
    let text = std::fs::read_to_string(&report).unwrap();
    std::fs::remove_file(&report).unwrap();
    // GNU time exits with the command's status; a signal is reported in text.
    assert!(!text.contains("signal"), "{args:?}: {text}");
    let peak = text.split_whitespace().last().unwrap().parse().unwrap();
    let code = output.status.code().expect("an exit code");
    (
        code,
        String::from_utf8_lossy(&output.stdout).into_owned(),
        peak,
    )
}

fn lineage(i: u64) -> Vec<u8> {
    CommandLineage {
        command_metadata: None,
        trace: i,
        at_nanos: i as i128 * 1_000_000,
        clock_domain: "monotonic".to_owned(),
        origin: LineageOrigin::new("navigation/depth", "depth", "m", i as f64 * 0.01),
        holder: "controller".to_owned(),
        capability: "propulsion/vertical-thrust".to_owned(),
        requested: (i % 100) as f64 * 0.01,
        outcome: "accepted".to_owned(),
        applied: (i % 100) as f64 * 0.01,
        acted_rules: Vec::new(),
        reject_reason: None,
    }
    .to_json_bytes()
}

/// A Neuradix-profile MCAP with `count` lineage records, as `record export`
/// writes it.
fn write(path: &Path, count: u64) {
    let manifest = RecordingManifest::builder("mcap-memory")
        .channel(Channel {
            id: 1,
            name: LINEAGE_CHANNEL.to_owned(),
            schema_id: "application/vnd.neuradix.command-lineage+json".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut w = McapWriter::new(file, &manifest).unwrap();
    for i in 0..count {
        let at = Timestamp::new(ClockDomain::Monotonic, i as i128 * 1_000_000);
        w.write_record(1, i, at, &lineage(i)).unwrap();
    }
    w.finish().unwrap();
}

fn retained(path: &Path) -> Result<u64, RecordError> {
    let file = std::fs::File::open(path).unwrap();
    McapArchive::from_reader(file, McapImportLimits::default()).map(|a| a.retained_bytes())
}

fn commands(file: &Path, out: &Path) -> Vec<(&'static str, Vec<String>)> {
    let file = file.display().to_string();
    let out = out.display().to_string();
    let words: Vec<(&str, Vec<&str>)> = vec![
        ("record inspect", vec!["record", "inspect", &file]),
        ("replay run", vec!["replay", "run", &file]),
        (
            "explain command",
            vec!["explain", "command", &file, "--at", "1000000"],
        ),
        ("studio timeline", vec!["studio", "timeline", &file]),
        (
            "record export",
            vec!["record", "export", &file, "--out", &out],
        ),
        (
            "studio series",
            vec![
                "studio",
                "series",
                &file,
                "--field",
                "requested",
                "--channel",
                "1",
            ],
        ),
    ];
    words
        .into_iter()
        .map(|(name, w)| {
            let args = ["-o", "json"]
                .into_iter()
                .chain(w)
                .map(str::to_owned)
                .collect();
            (name, args)
        })
        .collect()
}

/// Run the CLI, optionally under an address-space cap in KiB. Returns the exit
/// code, or the terminating signal as a negative number.
fn neuradix(args: &[String], cap_kib: Option<u64>) -> (i32, String) {
    let bin = env!("CARGO_BIN_EXE_neuradix");
    let output = match cap_kib {
        None => Command::new(bin).args(args).output(),
        Some(kib) => Command::new("sh")
            .arg("-c")
            .arg("ulimit -v \"$1\" && shift && exec \"$@\"")
            .arg("sh")
            .arg(kib.to_string())
            .arg(bin)
            .args(args)
            .env("MALLOC_ARENA_MAX", "1")
            .output(),
    }
    .expect("neuradix should run");
    let code = output
        .status
        .code()
        .or(output.status.signal().map(|s| -s))
        .expect("an exit code or a signal");
    (code, String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn ui_queries_over_mcap_stay_within_their_budgets() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mcap-memory-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Size the workloads from the importer's own charge per record.
    let probe = dir.join("probe.mcap");
    write(&probe, 1000);
    let per_record = retained(&probe).unwrap() / 1000;
    let near_count = RETAINED_CAP * 9 / 10 / per_record;
    let over_count = RETAINED_CAP * 11 / 10 / per_record;
    let near = dir.join("near.mcap");
    let over = dir.join("over.mcap");
    write(&near, near_count);
    write(&over, over_count);
    let near_retained = retained(&near).unwrap();
    assert!(near_retained <= RETAINED_CAP && near_retained > RETAINED_CAP * 8 / 10);
    assert!(matches!(
        retained(&over),
        Err(RecordError::ImportLimit {
            kind: "retained bytes",
            ..
        })
    ));
    eprintln!(
        "near: {near_count} records, {near_retained} retained bytes, {} file bytes; \
         over: {over_count} records, {} file bytes",
        std::fs::metadata(&near).unwrap().len(),
        std::fs::metadata(&over).unwrap().len()
    );

    // Refusals first: every command refuses the file over the cap.
    let out = dir.join("export.mcap");
    let refusal = format!(
        "invalid recording `{}`: MCAP import retained bytes limit exceeded (67108864)",
        over.display()
    );
    for (name, args) in commands(&over, &out) {
        let (code, stdout, peak) = measured(&args, &dir);
        let envelope = ParsedEnvelope::parse(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}"));
        assert_eq!(code, 1, "{name}: {stdout}");
        let want = if name == "record inspect" {
            "invalid MCAP: MCAP import retained bytes limit exceeded (67108864)".to_owned()
        } else {
            refusal.clone()
        };
        assert_eq!(envelope.errors, vec![want], "{name}");
        eprintln!("refused {name}: peak {peak} KiB (budget {REFUSAL_PEAK_KIB} KiB)");
        assert!(peak < REFUSAL_PEAK_KIB, "{name}: {peak} KiB");
    }
    assert!(!out.exists());

    // Successes; `studio series` has its own budget.
    let mut uncapped = BTreeMap::new();
    for (name, args) in commands(&near, &out) {
        let (code, stdout, peak) = measured(&args, &dir);
        let envelope = ParsedEnvelope::parse(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}"));
        assert_eq!(code, 0, "{name}: {}", &stdout[..stdout.len().min(500)]);
        assert_eq!(envelope.status, "success", "{name}");
        let budget = if name == "studio series" {
            SERIES_PEAK_KIB
        } else {
            SUCCESS_PEAK_KIB
        };
        eprintln!("succeeded {name}: peak {peak} KiB (budget {budget} KiB)");
        assert!(peak < budget, "{name}: {peak} KiB");
        uncapped.insert(name, stdout);
    }
    // Every record reached each report.
    let count = |name: &str, field: &str| {
        ParsedEnvelope::parse(&uncapped[name])
            .unwrap()
            .data_field(field)
            .and_then(|v| v.as_u64())
    };
    assert_eq!(count("record inspect", "records"), Some(near_count));
    assert_eq!(count("replay run", "records"), Some(near_count));
    assert_eq!(count("studio timeline", "messages"), Some(near_count));
    assert_eq!(count("studio series", "count"), Some(near_count));
    let exported = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();

    // The address-space sweep. The export destination holds a sentinel, which
    // a failed export must leave as it was.
    let mut outcomes: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for cap_mib in [16u64, 32, 64, 128, 256] {
        let mut at_cap: BTreeMap<&str, String> = BTreeMap::new();
        for (name, args) in commands(&near, &out) {
            std::fs::write(&out, b"sentinel").unwrap();
            let (code, stdout) = neuradix(&args, Some(cap_mib << 10));
            let outcome = match code {
                0 => {
                    if name == "record export" {
                        assert_eq!(std::fs::read(&out).unwrap(), exported, "{name} {cap_mib}");
                    }
                    assert_eq!(stdout, uncapped[name], "{name} under {cap_mib} MiB");
                    "ok".to_owned()
                }
                1 => {
                    let envelope = ParsedEnvelope::parse(&stdout)
                        .unwrap_or_else(|e| panic!("{name} {cap_mib}: {e}: {stdout}"));
                    assert_eq!(envelope.status, "failure", "{name} {cap_mib}");
                    assert_eq!(
                        std::fs::read(&out).unwrap(),
                        b"sentinel",
                        "{name} {cap_mib}"
                    );
                    let error = envelope.errors.join("; ");
                    assert!(
                        error.contains("out of memory"),
                        "{name} under {cap_mib} MiB: {error}"
                    );
                    "out of memory".to_owned()
                }
                other => {
                    // Only the series report may abort, only by SIGABRT, and
                    // only once the same loader has succeeded at this cap.
                    assert_eq!(
                        (name, other),
                        ("studio series", -6),
                        "{cap_mib} MiB: {stdout}"
                    );
                    assert_eq!(
                        at_cap.get("studio timeline").map(String::as_str),
                        Some("ok"),
                        "studio series aborted under {cap_mib} MiB, where loading failed"
                    );
                    assert!(
                        stdout.is_empty(),
                        "studio series wrote before aborting under {cap_mib} MiB: {stdout}"
                    );
                    assert_eq!(
                        std::fs::read(&out).unwrap(),
                        b"sentinel",
                        "{name} {cap_mib}"
                    );
                    "aborted (SIGABRT)".to_owned()
                }
            };
            let leftovers: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| {
                    !["probe.mcap", "near.mcap", "over.mcap", "export.mcap"].contains(&n.as_str())
                })
                .collect();
            assert!(leftovers.is_empty(), "{name} {cap_mib}: left {leftovers:?}");
            at_cap.insert(name, outcome.clone());
            outcomes
                .entry(name)
                .or_default()
                .push(format!("{cap_mib} MiB: {outcome}"));
        }
    }
    for (name, list) in &outcomes {
        eprintln!("RLIMIT_AS {name}: {}", list.join(", "));
    }

    // The lowest cap at which `record inspect` succeeds, found by bisection,
    // must print the whole report, legacy digest included: a projection that
    // does not fit is a refusal, not a foreign archive's null digest.
    let (inspect, args) = commands(&near, &out).swap_remove(0);
    assert!(
        ParsedEnvelope::parse(&uncapped[inspect])
            .unwrap()
            .data_field("digest")
            .is_some_and(|d| d.is_string()),
        "the uncapped report has a digest"
    );
    let first = &outcomes[inspect];
    assert_eq!(first[0], "16 MiB: out of memory");
    assert_eq!(first[first.len() - 1], "256 MiB: ok");
    // A refused projection and a refused import give the same message.
    let (mut refused, mut complete) = (16u64, 256u64);
    while complete - refused > 1 {
        let mid = (refused + complete) / 2;
        let (code, stdout) = neuradix(&args, Some(mid << 10));
        match code {
            0 => {
                assert_eq!(stdout, uncapped[inspect], "{inspect} under {mid} MiB");
                complete = mid;
            }
            1 => {
                let error = ParsedEnvelope::parse(&stdout).unwrap().errors.join("; ");
                assert_eq!(
                    error, "invalid MCAP: recording i/o error: out of memory",
                    "{inspect} {mid} MiB"
                );
                refused = mid;
            }
            other => panic!("{inspect} under {mid} MiB ended with {other}: {stdout}"),
        }
    }
    eprintln!("{inspect}: refused under {refused} MiB, complete under {complete} MiB");
    std::fs::remove_dir_all(&dir).unwrap();
}
