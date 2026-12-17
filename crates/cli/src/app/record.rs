//! Recording commands: inspect, replay and export.
//!
//! Every command here, `explain command` and the studio commands load a
//! recording through [`load`]. Native (`.nrec`) input is bounded while it is
//! read: at most [`NativeReadLimits`] container bytes, records and manifest
//! bytes (defaults 256 MiB, 1 Mi and 16 MiB; the command-line flags can only
//! lower the first two). A regular file longer than the byte cap is refused
//! from its size before it is read. MCAP input keeps [`McapImportLimits`].

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use neuradix_record::{
    MAGIC, MCAP_MAGIC, McapArchive, McapImportLimits, McapRecording, McapWriter, NativeReadLimits,
    NativeRecording, Recording, replay_digest,
};
use serde_json::{Value, json};

use crate::app::{AppError, Outcome};
use crate::exit::ExitCode;

/// A recording loaded from either supported container.
pub(crate) struct Loaded {
    recording: Box<dyn Recording>,
    format: &'static str,
}

impl Loaded {
    /// Borrow the backend-neutral recording.
    pub(crate) fn recording(&self) -> &dyn Recording {
        self.recording.as_ref()
    }
}

/// Read a recording from disk, detecting the container format by magic bytes.
///
/// Native input is bounded by `limits` (see the module documentation); MCAP
/// input by [`McapImportLimits::default`].
pub(crate) fn load(file: &Path, limits: NativeReadLimits) -> Result<Loaded, AppError> {
    let (input, magic) = open(file)?;
    decode(file, input, magic, limits)
}

/// Decode an opened recording whose first eight bytes are `magic`.
fn decode(
    file: &Path,
    input: File,
    magic: [u8; 8],
    limits: NativeReadLimits,
) -> Result<Loaded, AppError> {
    let invalid = |e: neuradix_record::RecordError| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("invalid recording `{}`: {e}", file.display()),
        )
    };

    if magic == MCAP_MAGIC {
        let recording =
            McapRecording::from_reader(input, McapImportLimits::default()).map_err(invalid)?;
        Ok(Loaded {
            recording: Box::new(recording),
            format: "mcap",
        })
    } else if magic.starts_with(&MAGIC) {
        // The probe has been read and the input not rewound: the reader goes on
        // from it, so a pipe works. The size check, the byte, record and
        // manifest caps all apply before the whole input is buffered.
        let recording = NativeRecording::from_file(input, &magic, limits).map_err(invalid)?;
        Ok(Loaded {
            recording: Box::new(recording),
            format: "native",
        })
    } else {
        Err(AppError::message(
            ExitCode::GeneralFailure,
            format!(
                "unrecognized recording `{}`: not a native (.nrec) or MCAP container",
                file.display()
            ),
        ))
    }
}

/// Open a recording and read its eight-byte probe.
///
/// Native input is left just past the probe, which [`decode`] hands back to the
/// reader, so native input need not be seekable. Any other input is rewound to
/// its start, as before, so MCAP and unrecognized input keep their diagnostics.
fn open(file: &Path) -> Result<(File, [u8; 8]), AppError> {
    let io = |e| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("could not read recording `{}`: {e}", file.display()),
        )
    };
    let mut input = File::open(file).map_err(io)?;
    let mut magic = [0; 8];
    input.read_exact(&mut magic).map_err(io)?;
    if !magic.starts_with(&MAGIC) {
        input.seek(SeekFrom::Start(0)).map_err(io)?;
    }
    Ok((input, magic))
}

/// `neuradix record inspect <file>` — works for native or MCAP recordings.
pub fn inspect(file: &Path, limits: NativeReadLimits) -> Result<Outcome, AppError> {
    let (input, magic) = open(file)?;
    if magic == MCAP_MAGIC {
        let archive =
            McapArchive::from_reader(input, McapImportLimits::default()).map_err(|e| {
                AppError::message(ExitCode::GeneralFailure, format!("invalid MCAP: {e}"))
            })?;
        let summary = archive.summary();
        let channels: Vec<Value> = summary
            .channels()
            .values()
            .map(|c| {
                json!({
                    "id": c.id, "name": c.topic, "schemaId": c.schema_id,
                    "messageEncoding": c.message_encoding, "metadata": c.metadata,
                    "records": summary.channel_message_counts()[&c.id],
                })
            })
            .collect();
        let schemas: Vec<Value> = summary
            .schemas()
            .values()
            .map(|s| {
                json!({
                    "id": s.id, "name": s.name, "encoding": s.encoding, "bytes": s.data.len(),
                })
            })
            .collect();
        let metadata: Vec<Value> = summary
            .metadata()
            .values()
            .map(|m| json!({"name": m.name, "entries": m.entries}))
            .collect();
        let mut output = json!({
            "format": "mcap", "profile": summary.header().profile, "writer": summary.header().library,
            "records": archive.messages().len(), "channels": channels, "schemas": schemas,
            "metadata": metadata, "auxiliaryRecords": archive.auxiliary().len(),
            "timestampSemantics": "raw log/publish nanoseconds; epoch is producer-defined",
            "inputBytes": summary.stats().input_bytes, "retainedBytes": archive.retained_bytes(),
        });
        // Preserve the historical digest only where the checked projection is
        // lossless. A foreign archive still inspects, with no legacy digest
        // claim; a refused allocation is an error, not a foreign archive.
        output["digest"] = match archive.try_into_recording() {
            Ok(recording) => json!(replay_digest(&recording)),
            Err(e @ neuradix_record::RecordError::Io(_)) => {
                return Err(AppError::message(
                    ExitCode::GeneralFailure,
                    format!("invalid MCAP: {e}"),
                ));
            }
            Err(_) => Value::Null,
        };
        return Ok(Outcome::new(output));
    }
    let loaded = decode(file, input, magic, limits)?;
    let recording = loaded.recording();
    let manifest = recording.manifest();

    // One pass over the records, so a manifest that lists many (or repeated)
    // channels costs a lookup per channel rather than a scan of every record.
    let mut counts: HashMap<u16, usize> = HashMap::new();
    for record in recording.records() {
        *counts.entry(record.channel_id).or_default() += 1;
    }

    let channels: Vec<Value> = manifest
        .channels
        .iter()
        .map(|c| {
            let mut channel = json!({
                "id": c.id,
                "name": c.name,
                "schemaId": c.schema_id,
                "clockDomain": c.clock_domain,
                "records": counts.get(&c.id).copied().unwrap_or(0),
            });
            // Additive: present only when the recording records a wire binding.
            if let Some(wire) = &c.wire {
                channel["codecId"] = json!(wire.codec_id);
                channel["wireId"] = json!(wire.wire_id);
            }
            channel
        })
        .collect();
    let software: Vec<Value> = manifest
        .software
        .iter()
        .map(|s| json!({ "name": s.name, "version": s.version }))
        .collect();

    Ok(Outcome::new(json!({
        "format": loaded.format,
        "formatVersion": manifest.format_version,
        "writer": manifest.writer,
        "note": manifest.note,
        "seed": manifest.seed,
        "records": recording.records().len(),
        "digest": replay_digest(recording),
        "channels": channels,
        "software": software,
    })))
}

/// `neuradix replay run <file> [--expect-digest <sha256:...>]` — native or MCAP.
pub fn replay_run(
    file: &Path,
    expect_digest: Option<&str>,
    limits: NativeReadLimits,
) -> Result<Outcome, AppError> {
    let loaded = load(file, limits)?;
    let recording = loaded.recording();
    let digest = replay_digest(recording);
    let data = json!({
        "format": loaded.format,
        "records": recording.records().len(),
        "channels": recording.manifest().channels.len(),
        "digest": digest,
    });

    if let Some(expected) = expect_digest
        && expected != digest
    {
        return Err(AppError {
            exit: ExitCode::DeterminismMismatch,
            errors: vec![format!(
                "replay digest mismatch: expected `{expected}`, got `{digest}`"
            )],
            data,
        });
    }

    Ok(Outcome::new(data))
}

/// `neuradix record export <file> --out <path>` — re-encode any recording as MCAP.
///
/// The MCAP replay digest is identical to the source recording's, so exporting
/// preserves the legacy record digest. Foreign MCAP that cannot be represented
/// by the existing writer rejects explicitly; container support is not ROS decoding.
pub fn export(file: &Path, out: &Path, limits: NativeReadLimits) -> Result<Outcome, AppError> {
    let loaded = load(file, limits)?;
    let recording = loaded.recording();
    let source_digest = replay_digest(recording);

    let (temporary, output) = PartialOutput::create(out).map_err(|e| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("could not create export: {e}"),
        )
    })?;
    let mut writer = McapWriter::new(output, recording.manifest()).map_err(|e| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("could not start MCAP writer: {e}"),
        )
    })?;
    for record in recording.records() {
        writer
            .write_record(
                record.channel_id,
                record.sequence,
                record.timestamp,
                &record.payload,
            )
            .map_err(|e| {
                AppError::message(
                    ExitCode::GeneralFailure,
                    format!("could not encode MCAP: {e}"),
                )
            })?;
    }
    let output = writer.finish().map_err(|e| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("could not finish MCAP: {e}"),
        )
    })?;

    let bytes = output
        .metadata()
        .map_err(|e| {
            AppError::message(
                ExitCode::GeneralFailure,
                format!("could not inspect export: {e}"),
            )
        })?
        .len();
    drop(output);
    std::fs::rename(&temporary.0, out).map_err(|e| {
        AppError::message(
            ExitCode::GeneralFailure,
            format!("could not publish export: {e}"),
        )
    })?;

    Ok(Outcome::new(json!({
        "sourceFormat": loaded.format,
        "outputFormat": "mcap",
        "file": out.display().to_string(),
        "bytes": bytes,
        "records": recording.records().len(),
        "digest": source_digest,
    })))
}

// Partial files are provisional and removed on every error path. Rename occurs
// only after successful finish; arbitrary filesystem latency is not bounded here.
struct PartialOutput(std::path::PathBuf);
impl PartialOutput {
    fn create(out: &Path) -> std::io::Result<(Self, std::fs::File)> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        for _ in 0..16 {
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = out.with_file_name(format!(
                ".neuradix-export-{}-{id}.partial",
                std::process::id()
            ));
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => return Ok((Self(path), file)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other(
            "export temporary-name admission exhausted",
        ))
    }
}
impl Drop for PartialOutput {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
