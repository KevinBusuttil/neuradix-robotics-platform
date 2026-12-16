//! Bounded native reads in every command that loads a recording (M02.08):
//! `record inspect`, `replay run`, `record export`, `explain command`,
//! `studio timeline` and `studio series`.
//!
//! Each command must accept a valid recording at exactly its limits, refuse one
//! byte, record or manifest byte more with the library's message, keep the
//! diagnostics of malformed, truncated and short input, read native input from
//! a pipe, leave an existing export destination intact on failure and keep MCAP
//! behaviour unchanged.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use neuradix_record::{
    Channel, NativeReadLimits, NativeRecordWriter, NativeRecording, RecordingManifest,
    replay_digest,
};
use neuradix_safety::{CommandLineage, LINEAGE_CHANNEL, LineageOrigin};
use neuradix_testkit::cli_output::ParsedEnvelope;
use neuradix_time::{ClockDomain, Timestamp};

/// The six commands, by short name.
const OPS: [&str; 6] = [
    "inspect", "replay", "export", "explain", "timeline", "series",
];

/// A scratch directory unique to one test.
struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("native-bounds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn write(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.path(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
    fn listing(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The arguments for one command on `file`, writing any export to `out`.
fn op_args(op: &str, file: &Path, out: &Path) -> Vec<String> {
    let file = file.display().to_string();
    let words: Vec<String> = match op {
        "inspect" => vec!["record".into(), "inspect".into(), file],
        "replay" => vec!["replay".into(), "run".into(), file],
        "export" => vec![
            "record".into(),
            "export".into(),
            file,
            "--out".into(),
            out.display().to_string(),
        ],
        "explain" => vec![
            "explain".into(),
            "command".into(),
            file,
            "--at".into(),
            "250".into(),
        ],
        "timeline" => vec!["studio".into(), "timeline".into(), file],
        "series" => vec![
            "studio".into(),
            "series".into(),
            file,
            "--field".into(),
            "requested".into(),
        ],
        other => panic!("unknown op {other}"),
    };
    let mut args = vec!["-o".to_owned(), "json".to_owned()];
    args.extend(words);
    args
}

struct Run {
    stdout: String,
    code: i32,
}
impl Run {
    fn envelope(&self) -> ParsedEnvelope {
        ParsedEnvelope::parse(&self.stdout).unwrap_or_else(|e| panic!("{e}: {}", self.stdout))
    }
    fn only_error(&self) -> String {
        let envelope = self.envelope();
        assert_eq!(envelope.status, "failure", "{}", self.stdout);
        assert_eq!(envelope.errors.len(), 1, "{}", self.stdout);
        envelope.errors[0].clone()
    }
}

fn neuradix(args: &[String]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_neuradix"))
        .args(args)
        .output()
        .expect("neuradix binary should run");
    Run {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        code: output.status.code().unwrap_or(-1),
    }
}

/// Run one command with extra flags appended.
fn run_op(op: &str, file: &Path, out: &Path, extra: &[String]) -> Run {
    let mut args = op_args(op, file, out);
    args.extend(extra.iter().cloned());
    neuradix(&args)
}

fn limit_flags(bytes: u64, records: u64) -> Vec<String> {
    vec![
        "--max-input-bytes".into(),
        bytes.to_string(),
        "--max-records".into(),
        records.to_string(),
    ]
}

fn lineage(trace: u64, at_nanos: i128, requested: f64) -> CommandLineage {
    CommandLineage {
        command_metadata: None,
        trace,
        at_nanos,
        clock_domain: "monotonic".to_owned(),
        origin: LineageOrigin::new("navigation/vehicle-depth", "depth", "m", 12.0),
        holder: "depth-controller".to_owned(),
        capability: "propulsion/vertical-thrust".to_owned(),
        requested,
        outcome: "accepted".to_owned(),
        applied: requested,
        acted_rules: Vec::new(),
        reject_reason: None,
    }
}

fn lineage_channel(id: u16) -> Channel {
    Channel {
        id,
        name: LINEAGE_CHANNEL.to_owned(),
        schema_id: "application/vnd.neuradix.command-lineage+json".to_owned(),
        clock_domain: "monotonic".to_owned(),
        wire: None,
    }
}

/// A recording every command accepts: four lineage records on channel 0 and
/// three opaque telemetry records on channel 1. Returns its bytes and record count.
fn fixture() -> (Vec<u8>, u64) {
    let manifest = RecordingManifest::builder("native-bounds")
        .channel(lineage_channel(0))
        .channel(Channel {
            id: 1,
            name: "telemetry/depth".to_owned(),
            schema_id: "sha256:depth".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .build();
    let mut w = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    let mut records = 0;
    for i in 0..4u64 {
        let e = lineage(i, 100 * (i as i128 + 1), i as f64 * 0.5);
        w.write_record(
            0,
            i,
            Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
            &e.to_json_bytes(),
        )
        .unwrap();
        records += 1;
        if i < 3 {
            w.write_record(
                1,
                i,
                Timestamp::new(ClockDomain::Monotonic, 100 * i as i128 + 50),
                &[i as u8; 9],
            )
            .unwrap();
            records += 1;
        }
    }
    (w.finish().unwrap(), records)
}

/// The success data of one command, without the export path (which differs
/// between runs).
fn data_of(run: &Run) -> serde_json::Value {
    let envelope = run.envelope();
    assert_eq!(envelope.status, "success", "{}", run.stdout);
    let mut data = envelope.data;
    if let Some(object) = data.as_object_mut() {
        object.remove("file");
    }
    data
}

fn invalid(path: &Path, message: &str) -> String {
    format!("invalid recording `{}`: {message}", path.display())
}

#[test]
fn valid_input_decodes_identically_at_and_below_the_default_limits() {
    let scratch = Scratch::new("valid");
    let (bytes, records) = fixture();
    let len = bytes.len() as u64;
    let source = scratch.write("source.nrec", &bytes);
    let digest = replay_digest(&NativeRecording::from_bytes(&bytes).unwrap());
    for op in OPS {
        let default_out = scratch.path(&format!("{op}-default.mcap"));
        let exact_out = scratch.path(&format!("{op}-exact.mcap"));
        let default = run_op(op, &source, &default_out, &[]);
        assert_eq!(default.code, 0, "{op}: {}", default.stdout);
        let exact = run_op(op, &source, &exact_out, &limit_flags(len, records));
        assert_eq!(exact.code, 0, "{op}: {}", exact.stdout);
        assert_eq!(data_of(&default), data_of(&exact), "{op}");
        match op {
            "inspect" | "replay" | "export" => {
                assert_eq!(
                    default.envelope().data_field("digest").unwrap(),
                    &serde_json::Value::String(digest.clone()),
                    "{op}"
                );
            }
            _ => {}
        }
        if op == "export" {
            assert_eq!(
                std::fs::read(&default_out).unwrap(),
                std::fs::read(&exact_out).unwrap()
            );
        }
        if op == "inspect" {
            // Records are counted per channel: four lineage, three telemetry.
            let channels = default.envelope().data["channels"].clone();
            let counts: Vec<_> = channels
                .as_array()
                .unwrap()
                .iter()
                .map(|c| (c["id"].clone(), c["records"].clone()))
                .collect();
            assert_eq!(
                counts,
                [(0.into(), 4.into()), (1.into(), 3.into())],
                "{}",
                default.stdout
            );
        }
    }
    // The source is never modified.
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
}

#[test]
fn one_over_either_limit_is_refused_by_every_command() {
    let scratch = Scratch::new("over");
    let (bytes, records) = fixture();
    let len = bytes.len() as u64;
    let source = scratch.write("source.nrec", &bytes);
    let dest = scratch.write("existing.mcap", b"preserve me");
    let before = scratch.listing();
    for op in OPS {
        let cases = [
            (
                limit_flags(len - 1, records),
                format!("native recording input bytes limit exceeded ({})", len - 1),
            ),
            (
                limit_flags(len, records - 1),
                format!("native recording records limit exceeded ({})", records - 1),
            ),
            (
                limit_flags(1, 1),
                "native recording input bytes limit exceeded (1)".to_owned(),
            ),
        ];
        for (flags, message) in cases {
            let run = run_op(op, &source, &dest, &flags);
            assert_eq!(run.code, 1, "{op} {flags:?}: {}", run.stdout);
            assert_eq!(run.only_error(), invalid(&source, &message), "{op}");
            assert!(run.envelope().data.is_null(), "{op}");
            assert_eq!(std::fs::read(&dest).unwrap(), b"preserve me", "{op}");
            assert_eq!(scratch.listing(), before, "{op}");
        }
    }
}

/// Offset of the last record's payload length field in `bytes`, given that
/// record's payload length.
fn last_payload_len_offset(bytes: &[u8], payload: usize) -> usize {
    bytes.len() - payload - 4
}

#[test]
fn malformed_lengths_are_truncations_in_every_command() {
    let scratch = Scratch::new("malformed");
    let (bytes, _) = fixture();
    let dest = scratch.write("existing.mcap", b"preserve me");

    // A manifest length of u32::MAX over a short file.
    let mut manifest = bytes.clone();
    manifest[7..11].copy_from_slice(&u32::MAX.to_le_bytes());
    let manifest_path = scratch.write("manifest-len.nrec", &manifest);

    // The last record (on channel 0, a lineage JSON payload) claims u32::MAX
    // payload bytes.
    let last = lineage(3, 400, 1.5).to_json_bytes();
    let at = last_payload_len_offset(&bytes, last.len());
    let mut payload = bytes.clone();
    payload[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    let payload_path = scratch.write("payload-len.nrec", &payload);
    let before = scratch.listing();

    for op in OPS {
        for (path, data, offset) in [
            (&manifest_path, &manifest, 11),
            (&payload_path, &payload, at + 4),
        ] {
            let want = NativeRecording::from_bytes(data).unwrap_err().to_string();
            assert_eq!(
                want,
                format!("recording is truncated or corrupt at byte offset {offset}")
            );
            let run = run_op(op, path, &dest, &[]);
            assert_eq!(run.code, 1, "{op}: {}", run.stdout);
            assert_eq!(run.only_error(), invalid(path, &want), "{op}");
        }
        assert_eq!(std::fs::read(&dest).unwrap(), b"preserve me", "{op}");
        assert_eq!(scratch.listing(), before, "{op}");
    }
}

/// The message a command gives for the native prefix `bytes[..end]`, as the
/// library decides it.
fn expected_for_prefix(path: &Path, bytes: &[u8], end: usize) -> Option<String> {
    if end < 8 {
        return Some(format!(
            "could not read recording `{}`: failed to fill whole buffer",
            path.display()
        ));
    }
    NativeRecording::from_bytes(&bytes[..end])
        .err()
        .map(|e| invalid(path, &e.to_string()))
}

#[test]
fn every_truncation_matches_the_library() {
    let scratch = Scratch::new("truncated");
    let (bytes, _) = fixture();
    let path = scratch.path("cut.nrec");
    let out = scratch.path("never.mcap");
    // Every cut for `replay run`.
    for end in 0..bytes.len() {
        std::fs::write(&path, &bytes[..end]).unwrap();
        let run = run_op("replay", &path, &out, &[]);
        match expected_for_prefix(&path, &bytes, end) {
            Some(want) => {
                assert_eq!(run.code, 1, "cut {end}: {}", run.stdout);
                assert_eq!(run.only_error(), want, "cut {end}");
            }
            None => assert_eq!(run.code, 0, "cut {end}: {}", run.stdout),
        }
    }
    // Sampled cuts, including every boundary of the header, for all six.
    let n = bytes.len();
    let cuts = [0, 5, 7, 8, 10, 11, 12, 40, n / 3, n / 2, n - 31, n - 1];
    for op in OPS {
        for end in cuts {
            std::fs::write(&path, &bytes[..end]).unwrap();
            let run = run_op(op, &path, &out, &[]);
            let want = expected_for_prefix(&path, &bytes, end).expect("every cut is invalid");
            assert_eq!(run.code, 1, "{op} cut {end}: {}", run.stdout);
            assert_eq!(run.only_error(), want, "{op} cut {end}");
            assert!(!out.exists(), "{op} cut {end}");
        }
    }
}

#[test]
fn short_files_and_directories_keep_their_diagnostics() {
    let scratch = Scratch::new("short");
    let (bytes, _) = fixture();
    let out = scratch.path("never.mcap");
    for op in OPS {
        for end in [0usize, 1, 6, 7, 8, 9, 10, 11] {
            let path = scratch.write(&format!("short-{end}.nrec"), &bytes[..end]);
            let want = match end {
                0..=7 => format!(
                    "could not read recording `{}`: failed to fill whole buffer",
                    path.display()
                ),
                8..=10 => invalid(&path, "recording is truncated or corrupt at byte offset 7"),
                _ => invalid(&path, "recording is truncated or corrupt at byte offset 11"),
            };
            let run = run_op(op, &path, &out, &[]);
            assert_eq!(run.code, 1, "{op} {end}: {}", run.stdout);
            assert_eq!(run.only_error(), want, "{op} {end}");
        }
        #[cfg(target_os = "linux")]
        {
            let run = run_op(op, &scratch.0, &out, &[]);
            assert_eq!(run.code, 1, "{op}: {}", run.stdout);
            assert_eq!(
                run.only_error(),
                format!(
                    "could not read recording `{}`: Is a directory (os error 21)",
                    scratch.0.display()
                ),
                "{op}"
            );
        }
        let missing = scratch.path("missing.nrec");
        let run = run_op(op, &missing, &out, &[]);
        assert_eq!(run.code, 1, "{op}");
        assert!(
            run.only_error().starts_with(&format!(
                "could not read recording `{}`: ",
                missing.display()
            )),
            "{op}: {}",
            run.stdout
        );
        assert!(!out.exists());
    }
}

#[test]
fn limit_flags_are_usage_errors_out_of_range() {
    let scratch = Scratch::new("flags");
    let (bytes, _) = fixture();
    let source = scratch.write("source.nrec", &bytes);
    let out = scratch.path("never.mcap");
    let bad = [
        ["--max-input-bytes", "0"],
        ["--max-input-bytes", "268435457"],
        ["--max-input-bytes", "-1"],
        ["--max-records", "0"],
        ["--max-records", "1048577"],
        ["--max-records", "many"],
    ];
    for op in OPS {
        for flag in bad {
            let mut args = op_args(op, &source, &out);
            args.extend(flag.iter().map(|s| s.to_string()));
            let output = Command::new(env!("CARGO_BIN_EXE_neuradix"))
                .args(&args)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{op} {flag:?}");
            assert!(output.stdout.is_empty(), "{op} {flag:?}");
        }
        // The maxima themselves are accepted.
        let run = run_op(
            op,
            &source,
            &out,
            &limit_flags(NativeReadLimits::DEFAULT_MAX_BYTES, 1 << 20),
        );
        assert_eq!(run.code, 0, "{op}: {}", run.stdout);
        let _ = std::fs::remove_file(&out);
    }
}

/// Feed `bytes` to one command's `/dev/stdin` in writes of one to seven bytes.
#[cfg(target_os = "linux")]
fn run_piped(op: &str, bytes: &[u8], out: &Path, extra: &[String]) -> Run {
    let mut args = op_args(op, Path::new("/dev/stdin"), out);
    args.extend(extra.iter().cloned());
    let mut child = Command::new(env!("CARGO_BIN_EXE_neuradix"))
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let data = bytes.to_vec();
    let feeder = std::thread::spawn(move || {
        let mut at = 0;
        let mut step = 1;
        while at < data.len() {
            let end = (at + step).min(data.len());
            // A refusing reader closes the pipe early.
            if stdin.write_all(&data[at..end]).is_err() {
                break;
            }
            at = end;
            step = step % 7 + 1;
            if at % 64 < step {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    });
    let output = child.wait_with_output().unwrap();
    feeder.join().unwrap();
    Run {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        code: output.status.code().unwrap_or(-1),
    }
}

#[cfg(target_os = "linux")]
#[test]
fn native_input_can_come_from_a_pipe() {
    let scratch = Scratch::new("pipe");
    let (bytes, records) = fixture();
    let len = bytes.len() as u64;
    let source = scratch.write("source.nrec", &bytes);
    for op in OPS {
        let file_out = scratch.path(&format!("{op}-file.mcap"));
        let pipe_out = scratch.path(&format!("{op}-pipe.mcap"));
        let from_file = run_op(op, &source, &file_out, &[]);
        let piped = run_piped(op, &bytes, &pipe_out, &limit_flags(len, records));
        assert_eq!(piped.code, 0, "{op}: {}", piped.stdout);
        assert_eq!(data_of(&from_file), data_of(&piped), "{op}");
        let refused = run_piped(op, &bytes, &pipe_out, &limit_flags(len - 1, records));
        assert_eq!(refused.code, 1, "{op}: {}", refused.stdout);
        assert_eq!(
            refused.only_error(),
            invalid(
                Path::new("/dev/stdin"),
                &format!("native recording input bytes limit exceeded ({})", len - 1)
            ),
            "{op}"
        );
        let refused = run_piped(op, &bytes, &pipe_out, &limit_flags(len, records - 1));
        assert_eq!(
            refused.only_error(),
            invalid(
                Path::new("/dev/stdin"),
                &format!("native recording records limit exceeded ({})", records - 1)
            ),
            "{op}"
        );
    }
}

fn mcap_fixture() -> Vec<u8> {
    let hex = include_str!("../../record/tests/fixtures/lz4.mcap.hex").trim();
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn mcap_input_ignores_the_native_flags() {
    let scratch = Scratch::new("mcap");
    let path = scratch.write("independent.mcap", &mcap_fixture());
    let out = scratch.path("never.mcap");
    let tight = limit_flags(1, 1);
    let inspect = run_op("inspect", &path, &out, &[]);
    assert_eq!(inspect.code, 0, "{}", inspect.stdout);
    let tight_inspect = run_op("inspect", &path, &out, &tight);
    assert_eq!(data_of(&inspect), data_of(&tight_inspect));
    assert_eq!(inspect.envelope().data_field("records").unwrap(), 3);
    // The lossy projection is refused the same way with or without the flags.
    for op in ["replay", "export", "timeline"] {
        let plain = run_op(op, &path, &out, &[]);
        let flagged = run_op(op, &path, &out, &tight);
        assert_eq!(plain.code, flagged.code, "{op}");
        assert_eq!(plain.stdout, flagged.stdout, "{op}");
        assert_ne!(plain.code, 0, "{op}: {}", plain.stdout);
        assert!(!out.exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn mcap_still_needs_a_seekable_file() {
    let bytes = mcap_fixture();
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("never-mcap-pipe.mcap");
    for op in OPS {
        let run = run_piped(op, &bytes, &out, &[]);
        assert_eq!(run.code, 1, "{op}: {}", run.stdout);
        assert_eq!(
            run.only_error(),
            "could not read recording `/dev/stdin`: Illegal seek (os error 29)",
            "{op}"
        );
    }
}

/// A native recording of `count` records, built directly: one lineage record
/// (trace 7 at 250 ns) on channel 1, then `count - 1` empty records on
/// channel 0, so that every command has something to report.
fn many_records(count: usize) -> Vec<u8> {
    let manifest = RecordingManifest::builder("native-bounds")
        .channel(Channel {
            id: 0,
            name: "telemetry/tick".to_owned(),
            schema_id: "sha256:tick".to_owned(),
            clock_domain: "monotonic".to_owned(),
            wire: None,
        })
        .channel(lineage_channel(1))
        .build();
    let mut w = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    let e = lineage(7, 250, 2.5);
    w.write_record(
        1,
        0,
        Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
        &e.to_json_bytes(),
    )
    .unwrap();
    let mut bytes = w.finish().unwrap();
    bytes.reserve(count * 31);
    for i in 1..count as u64 {
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&i.to_le_bytes());
        bytes.push(ClockDomain::Monotonic.code());
        bytes.extend_from_slice(&(i as i128).to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
    }
    bytes
}

/// Check one command's success on a recording made by `many_records(max)` or
/// `with_manifest_len(_)`, both of which hold the lineage record of trace 7.
fn assert_reports_the_lineage(op: &str, run: &Run, records: usize) {
    assert_eq!(
        run.code,
        0,
        "{op}: {}",
        &run.stdout[..run.stdout.len().min(400)]
    );
    let data = run.envelope().data;
    match op {
        "inspect" | "replay" => assert_eq!(data["records"], records, "{op}"),
        "explain" => assert_eq!(data["command"]["trace"], 7, "{op}"),
        "timeline" => assert_eq!(data["messages"], records, "{op}"),
        "series" => assert_eq!(data["count"], 1, "{op}"),
        _ => panic!("{op} is checked separately"),
    }
}

#[test]
fn the_default_record_cap_and_the_mcap_writer_limit() {
    let scratch = Scratch::new("default-records");
    let max = NativeReadLimits::DEFAULT_MAX_RECORDS;
    let at_cap = scratch.write("at-cap.nrec", &many_records(max));
    let over = scratch.write("over.nrec", &many_records(max + 1));
    let dest = scratch.write("existing.mcap", b"preserve me");
    let before = scratch.listing();

    for op in OPS {
        let run = run_op(op, &at_cap, &dest, &[]);
        if op == "export" {
            // Export reads a recording at the record cap, then stops at the
            // MCAP writer's own message limit.
            assert_eq!(run.code, 1, "{}", run.stdout);
            assert!(
                run.only_error()
                    .contains("MCAP write messages limit exceeded (1000000)"),
                "{}",
                run.stdout
            );
        } else {
            assert_reports_the_lineage(op, &run, max);
        }
        let run = run_op(op, &over, &dest, &[]);
        assert_eq!(run.code, 1, "{op}: {}", run.stdout);
        assert_eq!(
            run.only_error(),
            invalid(&over, "native recording records limit exceeded (1048576)"),
            "{op}"
        );
        // Neither failure touches an existing destination.
        assert_eq!(std::fs::read(&dest).unwrap(), b"preserve me", "{op}");
        assert_eq!(scratch.listing(), before, "{op}");
    }
}

/// A native recording whose manifest serializes to exactly `manifest_len` bytes,
/// with a lineage channel and one lineage record (trace 7 at 250 ns).
fn with_manifest_len(manifest_len: usize) -> Vec<u8> {
    let base = RecordingManifest::builder("native-bounds")
        .channel(lineage_channel(0))
        .note(String::new());
    let empty = serde_json_len(&base.clone().build());
    let manifest = base.note("x".repeat(manifest_len - empty)).build();
    let mut w = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    let e = lineage(7, 250, 2.5);
    w.write_record(
        0,
        0,
        Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
        &e.to_json_bytes(),
    )
    .unwrap();
    let bytes = w.finish().unwrap();
    assert_eq!(
        u32::from_le_bytes(bytes[7..11].try_into().unwrap()) as usize,
        manifest_len
    );
    bytes
}

fn serde_json_len(manifest: &RecordingManifest) -> usize {
    let bytes = NativeRecordWriter::new(Vec::new(), manifest)
        .unwrap()
        .finish()
        .unwrap();
    u32::from_le_bytes(bytes[7..11].try_into().unwrap()) as usize
}

#[test]
fn the_default_manifest_cap() {
    let scratch = Scratch::new("manifest");
    let max = NativeReadLimits::DEFAULT_MAX_MANIFEST_BYTES as usize;
    let exact = scratch.write("exact.nrec", &with_manifest_len(max));
    let over = scratch.write("over.nrec", &with_manifest_len(max + 1));
    let dest = scratch.write("existing.mcap", b"preserve me");
    let before = scratch.listing();
    for op in OPS {
        if op == "export" {
            // Export reads the manifest, then stops at the MCAP writer's own
            // manifest limit, leaving the destination intact.
            let run = run_op(op, &exact, &dest, &[]);
            assert_eq!(run.code, 1, "{}", run.stdout);
            assert_eq!(
                run.only_error(),
                "could not start MCAP writer: MCAP write manifest JSON bytes limit exceeded (65536)"
            );
            assert_eq!(std::fs::read(&dest).unwrap(), b"preserve me");
        } else {
            assert_reports_the_lineage(op, &run_op(op, &exact, &dest, &[]), 1);
        }
        assert_eq!(scratch.listing(), before, "{op}");
    }
    for op in OPS {
        let run = run_op(op, &over, &dest, &[]);
        assert_eq!(run.code, 1, "{op}");
        assert_eq!(
            run.only_error(),
            invalid(
                &over,
                "native recording manifest bytes limit exceeded (16777216)"
            ),
            "{op}"
        );
        assert_eq!(std::fs::read(&dest).unwrap(), b"preserve me", "{op}");
        assert_eq!(scratch.listing(), before, "{op}");
    }
}

/// Run with a deadline; a command still running at the deadline is killed and
/// the test fails.
fn run_within(args: &[String], deadline: Duration) -> Run {
    let mut child = Command::new(env!("CARGO_BIN_EXE_neuradix"))
        .args(args)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        std::io::Read::read_to_string(&mut { stdout }, &mut text).unwrap();
        text
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{args:?} exceeded {deadline:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    eprintln!("{} {}: {:?}", args[2], args[3], start.elapsed());
    Run {
        stdout: reader.join().unwrap(),
        code: status.code().unwrap_or(-1),
    }
}

#[test]
fn repeated_manifest_channels_cost_linear_work() {
    // 100,000 manifest entries for one lineage channel id (a 12 MiB
    // manifest) and 200,000 lineage records: a scan of the records per entry
    // is 2e10 steps, and decoding the records once per entry would hold 2e10
    // decoded lineages. Each command must finish well inside the deadline.
    const REPEATS: usize = 100_000;
    const RECORDS: u64 = 200_000;
    let scratch = Scratch::new("repeats");
    let mut builder = RecordingManifest::builder("native-bounds");
    for _ in 0..REPEATS {
        builder = builder.channel(lineage_channel(0));
    }
    let mut w = NativeRecordWriter::new(Vec::new(), &builder.build()).unwrap();
    for i in 0..RECORDS {
        let e = lineage(i, 10 * i as i128, i as f64);
        w.write_record(
            0,
            i,
            Timestamp::new(ClockDomain::Monotonic, e.at_nanos),
            &e.to_json_bytes(),
        )
        .unwrap();
    }
    let path = scratch.write("repeats.nrec", &w.finish().unwrap());
    let out = scratch.path("out.mcap");
    let deadline = Duration::from_secs(60);

    let inspect = run_within(&op_args("inspect", &path, &out), deadline);
    assert_eq!(inspect.code, 0, "{}", &inspect.stdout[..400]);
    let channels = inspect.envelope().data["channels"].clone();
    let channels = channels.as_array().unwrap();
    assert_eq!(channels.len(), REPEATS);
    assert!(channels.iter().all(|c| c["records"] == RECORDS));

    let mut args = op_args("explain", &path, &out);
    let at = args.iter().position(|a| a == "250").unwrap();
    args[at] = "100005".to_owned(); // equidistant from 100000 and 100010
    let explain = run_within(&args, deadline);
    assert_eq!(explain.code, 0, "{}", explain.stdout);
    let command = &explain.envelope().data["command"];
    assert_eq!(command["trace"], 10_000, "the first of equally close wins");

    let timeline = run_within(&op_args("timeline", &path, &out), deadline);
    assert_eq!(timeline.code, 0);
    let stats = timeline.envelope().data["channelStats"].clone();
    let stats = stats.as_array().unwrap();
    assert_eq!(stats.len(), REPEATS);
    assert!(stats.iter().all(|s| s == &stats[0]));
    assert_eq!(stats[0]["count"], RECORDS);
    assert_eq!(stats[0]["name"], LINEAGE_CHANNEL);
}

#[test]
fn no_command_reads_native_input_unbounded() {
    // Every native read in the CLI goes through `NativeRecording::from_file`.
    fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 10);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut from_file = std::collections::BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for banned in [
            "NativeRecording::from_bytes",
            "NativeRecording::from_reader",
        ] {
            assert!(!text.contains(banned), "{} uses {banned}", file.display());
        }
        let uses = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .map(|line| line.matches("NativeRecording::from_file").count())
            .sum::<usize>();
        if uses > 0 {
            let name = file.strip_prefix(&src).unwrap().to_string_lossy();
            from_file.insert(name.replace('\\', "/"), uses);
        }
    }
    // Once in the shared loader and once in `record migrate`, nowhere else.
    assert_eq!(
        from_file,
        [
            ("app/migrate.rs".to_owned(), 1),
            ("app/record.rs".to_owned(), 1)
        ]
        .into()
    );
}

#[test]
fn the_pinned_legacy_fixture_keeps_its_digest() {
    // The c8aa467 fixture's replay digest is pinned in its `expected.json`,
    // independently of this code; every digest-reporting command still gives
    // it, with the default limits and with limits exactly at its size.
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../record/tests/fixtures/legacy-scalar-c8aa467");
    let hex: String = std::fs::read_to_string(fixture.join("recording.nrec.hex"))
        .unwrap()
        .split_whitespace()
        .collect();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(fixture.join("expected.json")).unwrap())
            .unwrap();
    let digest = expected["source_digest"].as_str().unwrap();
    assert!(digest.starts_with("sha256:"));
    let records = NativeRecording::from_bytes(&bytes).unwrap().records().len() as u64;

    let scratch = Scratch::new("legacy");
    let source = scratch.write("legacy.nrec", &bytes);
    for flags in [Vec::new(), limit_flags(bytes.len() as u64, records)] {
        for op in ["inspect", "replay"] {
            let run = run_op(op, &source, &scratch.path("never.mcap"), &flags);
            assert_eq!(run.code, 0, "{op}: {}", run.stdout);
            assert_eq!(
                run.envelope().data_field("digest").unwrap(),
                digest,
                "{op} {flags:?}"
            );
        }
        // Export refuses the fixture's negative timestamps, as before M02.08,
        // and leaves nothing behind.
        let out = scratch.path("legacy.mcap");
        let run = run_op("export", &source, &out, &flags);
        assert_eq!(run.code, 1, "{}", run.stdout);
        assert_eq!(
            run.only_error(),
            "could not encode MCAP: record timestamp -10 ns is out of range for this container"
        );
        assert_eq!(scratch.listing(), ["legacy.nrec"]);
    }
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
}
