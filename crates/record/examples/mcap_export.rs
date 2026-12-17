//! Independent-export and bounded-memory workload producer; no whole-file buffer.
//!
//! Modes:
//! - `fixture OUT` and `MIB OUT`: the fixed export and the payload workloads.
//! - `roundtrip IN OUT`: stream any supported MCAP into a new export through the
//!   public API, finishing it only after the whole import succeeded; on any
//!   error the provisional output is aborted and deleted. Prints one `RESULT`
//!   JSON line with the message digest that `generate.py` computes.
//! - `roundtrip-fail-at N IN OUT`: the same through a sink that accepts N bytes
//!   and then fails every write and flush; the partial output is kept so an
//!   independent reader can be shown to refuse it.
//! - `refuse-output MIB OUT`: a payload workload whose output cap is smaller
//!   than the workload, refused at admission; the partial output is deleted.
use neuradix_record::{
    McapChannel, McapEventKind, McapHeader, McapImportLimits, McapMessageRef, McapMetadata,
    McapSchema, McapStreamWriter, McapWriteLimits, import_mcap,
};
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::{collections::BTreeMap, fs::File};

/// A file sink that accepts `left` more bytes, then fails every write/flush.
struct FailAfter {
    file: File,
    left: Option<u64>,
}
impl Write for FailAfter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let n = match self.left {
            None => data.len(),
            Some(0) if !data.is_empty() => return Err(io::Error::other("injected sink failure")),
            Some(left) => data.len().min(left as usize),
        };
        let written = self.file.write(&data[..n])?;
        if let Some(left) = &mut self.left {
            *left -= written as u64;
        }
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.left == Some(0) {
            return Err(io::Error::other("injected flush failure"));
        }
        self.file.flush()
    }
}

fn round_trip(
    input: &str,
    output: &str,
    fail_at: Option<u64>,
) -> Result<(), Box<dyn std::error::Error>> {
    let import = McapImportLimits::default()
        .with_input_bytes(1 << 30)?
        .with_record_bytes(2 << 20)?
        .with_chunk_bytes(2 << 20)?
        .with_decoded_bytes(1 << 30)?;
    let policy = McapWriteLimits::default().with_output_bytes(1 << 30)?;
    let mut sink = Some(FailAfter {
        file: File::create(output)?,
        left: fail_at,
    });
    let mut writer: Option<McapStreamWriter<FailAfter>> = None;
    let mut hash = Sha256::new();
    let mut channels = BTreeMap::<u16, u64>::new();
    let mut skipped = BTreeMap::<u8, u64>::new();
    let result = import_mcap(File::open(input)?, import, |event| {
        match event.kind {
            McapEventKind::Header(h) => {
                writer = Some(McapStreamWriter::new(
                    sink.take().expect("one header"),
                    &McapHeader {
                        profile: h.profile.clone(),
                        library: concat!("neuradix-record/", env!("CARGO_PKG_VERSION")).into(),
                    },
                    policy,
                )?);
            }
            McapEventKind::Schema(s) => writer.as_mut().unwrap().schema(s)?,
            McapEventKind::Channel(c) => writer.as_mut().unwrap().channel(c)?,
            McapEventKind::Metadata(m) => writer.as_mut().unwrap().metadata(m)?,
            McapEventKind::Message(m) => {
                writer.as_mut().unwrap().message(m)?;
                hash.update(m.channel_id.to_le_bytes());
                hash.update(m.sequence.to_le_bytes());
                hash.update(m.log_time.to_le_bytes());
                hash.update(m.publish_time.to_le_bytes());
                hash.update((m.data.len() as u64).to_le_bytes());
                hash.update(m.data);
                *channels.entry(m.channel_id).or_default() += 1;
            }
            // Source indexes, Statistics and summary offsets describe the
            // source's layout; the writer computes its own Statistics.
            McapEventKind::Auxiliary { opcode, .. } => *skipped.entry(opcode).or_default() += 1,
        }
        Ok(())
    });
    let outcome = match (result, writer) {
        (Ok(summary), Some(writer)) => writer.finish().map(|_| summary),
        (Ok(_), None) => unreachable!("a successful import starts with a header"),
        (Err(error), Some(writer)) => {
            drop(writer.abort());
            Err(error)
        }
        (Err(error), None) => Err(error),
    };
    let summary = match outcome {
        Ok(summary) => summary,
        Err(error) => {
            // Provisional output is never left for publication, except where
            // the caller asked to keep it as evidence.
            if fail_at.is_none() {
                std::fs::remove_file(output)?;
            }
            return Err(error.into());
        }
    };
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let counts: Vec<String> = channels
        .iter()
        .map(|(k, v)| format!("\"{k}\":{v}"))
        .collect();
    let skipped: Vec<String> = skipped
        .iter()
        .map(|(k, v)| format!("\"{k}\":{v}"))
        .collect();
    println!(
        "RESULT {{\"messages\":{},\"channels\":{{{}}},\"digest\":\"{digest}\",\"skipped_auxiliary\":{{{}}},\"output_bytes\":{}}}",
        summary.stats().messages,
        counts.join(","),
        skipped.join(","),
        std::fs::metadata(output)?.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let mode = &args[1];
    match mode.as_str() {
        "roundtrip" => return round_trip(&args[2], &args[3], None),
        "roundtrip-fail-at" => return round_trip(&args[3], &args[4], Some(args[2].parse()?)),
        "refuse-output" => {
            let mib: usize = args[2].parse()?;
            let policy = McapWriteLimits::default().with_output_bytes(16 << 20)?;
            let mut writer = McapStreamWriter::new(
                File::create(&args[3])?,
                &McapHeader {
                    profile: "neuradix-export-evidence".into(),
                    library: "neuradix-record/0.0.1".into(),
                },
                policy,
            )?;
            writer.channel(&McapChannel {
                id: 1,
                schema_id: 0,
                topic: "load".into(),
                message_encoding: "opaque".into(),
                metadata: BTreeMap::new(),
            })?;
            let payload = vec![0xa5; 64 << 10];
            let mut accepted = 0;
            let error = (0..mib * 16).find_map(|index| {
                let result = writer.message(McapMessageRef {
                    channel_id: 1,
                    sequence: index as u32,
                    log_time: index as u64,
                    publish_time: index as u64,
                    data: &payload,
                });
                accepted += usize::from(result.is_ok());
                result.err()
            });
            drop(writer.abort());
            std::fs::remove_file(&args[3])?;
            let error = error.ok_or("the output cap never refused")?;
            println!("refuse-output: accepted {accepted} messages, then: {error}");
            return Err(error.into());
        }
        _ => {}
    }
    let policy = McapWriteLimits::default().with_output_bytes(256 << 20)?;
    let mut writer = McapStreamWriter::new(
        File::create(&args[2])?,
        &McapHeader {
            profile: "neuradix-export-evidence".into(),
            library: "neuradix-record/0.0.1".into(),
        },
        policy,
    )?;
    writer.schema(&McapSchema {
        id: 42,
        name: "example/Bytes".into(),
        encoding: "custom/schema".into(),
        data: b"\0schema\xff".to_vec(),
    })?;
    writer.channel(&McapChannel {
        id: 7,
        schema_id: 42,
        topic: "sensor/bytes".into(),
        message_encoding: "opaque/custom".into(),
        metadata: BTreeMap::from([
            ("clock.source".into(), "device-boot".into()),
            ("clock.log".into(), "host-boot".into()),
        ]),
    })?;
    writer.channel(&McapChannel {
        id: 0,
        schema_id: 0,
        topic: "raw".into(),
        message_encoding: String::new(),
        metadata: BTreeMap::from([("note".into(), "no inferred epoch".into())]),
    })?;
    writer.metadata(&McapMetadata {
        name: "provenance".into(),
        entries: BTreeMap::from([
            ("producer".into(), "neuradix".into()),
            ("time".into(), "raw ns".into()),
        ]),
    })?;
    if mode == "fixture" {
        for (channel_id, sequence, log_time, publish_time, data) in [
            (7, 0, 1, 0, b"\0\x01\xff".as_slice()),
            (0, 5, 9, 7, b"".as_slice()),
            (7, u32::MAX, u64::MAX, u64::MAX - 1, b"hello".as_slice()),
        ] {
            writer.message(McapMessageRef {
                channel_id,
                sequence,
                log_time,
                publish_time,
                data,
            })?;
        }
    } else {
        let mib: usize = mode.parse()?;
        let payload = vec![0xa5; 64 << 10];
        for index in 0..mib * 16 {
            writer.message(McapMessageRef {
                channel_id: 7,
                sequence: index as u32,
                log_time: index as u64,
                publish_time: index as u64,
                data: &payload,
            })?;
        }
    }
    writer.flush()?;
    assert!(std::fs::metadata(&args[2])?.len() > 8);
    println!(
        "messages={} state_bytes={} projected_file_bytes={}",
        writer.stats().messages,
        writer.stats().state_bytes,
        writer.projected_final_bytes()
    );
    writer.finish()?;
    Ok(())
}
