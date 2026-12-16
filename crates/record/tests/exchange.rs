//! M02.09 independent MCAP exchange qualification.
//!
//! The representative fixtures come from the official Python writer
//! (`fixtures/generate.py`); `fixtures/representative.json` is that generator's
//! own definition of their contents. Expectations come from that file and from
//! this file's own parse of the fixtures, never from Neuradix code; the one
//! exception is the exact state and retained budgets, which are Neuradix's own
//! accounting policy. Each case runs in a child with an external wall deadline.
use neuradix_record::{
    MCAP_MAGIC, McapArchive, McapChannel, McapEventKind, McapHeader, McapImportLimits, McapMessage,
    McapMetadata, McapSchema, McapStreamWriter, McapWriteLimits, RecordError, import_mcap,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

const SUPPORTED: [&str; 5] = [
    "representative-unchunked",
    "representative-raw",
    "representative-lz4",
    "representative-lz4-default-crc",
    "representative-lz4-streamed",
];
/// Variants whose producer enabled the data-section CRC as well.
const DATA_CRC: [&str; 3] = [
    "representative-unchunked",
    "representative-raw",
    "representative-lz4",
];

fn fixture(name: &str) -> Vec<u8> {
    let text = std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}.mcap.hex",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let text = text.trim();
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}
fn expected() -> Value {
    let text = std::fs::read_to_string(format!(
        "{}/tests/fixtures/representative.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    serde_json::from_str(&text).unwrap()
}
fn hex(text: &Value) -> Vec<u8> {
    let text = text.as_str().unwrap();
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}
fn int(value: &Value) -> u64 {
    value.as_u64().unwrap()
}
fn strings(value: &Value) -> BTreeMap<String, String> {
    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect()
}
fn expected_schemas(e: &Value) -> BTreeMap<u16, McapSchema> {
    e["schemas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let id = int(&s["id"]) as u16;
            let schema = McapSchema {
                id,
                name: s["name"].as_str().unwrap().into(),
                encoding: s["encoding"].as_str().unwrap().into(),
                data: hex(&s["data"]),
            };
            (id, schema)
        })
        .collect()
}
fn expected_channels(e: &Value) -> BTreeMap<u16, McapChannel> {
    e["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let id = int(&c["id"]) as u16;
            let channel = McapChannel {
                id,
                schema_id: int(&c["schema_id"]) as u16,
                topic: c["topic"].as_str().unwrap().into(),
                message_encoding: c["message_encoding"].as_str().unwrap().into(),
                metadata: strings(&c["metadata"]),
            };
            (id, channel)
        })
        .collect()
}
fn expected_metadata(e: &Value) -> Vec<McapMetadata> {
    e["metadata"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| McapMetadata {
            name: m["name"].as_str().unwrap().into(),
            entries: strings(&m["entries"]),
        })
        .collect()
}
fn expected_messages(e: &Value) -> Vec<McapMessage> {
    e["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| McapMessage {
            channel_id: int(&m["channel_id"]) as u16,
            sequence: int(&m["sequence"]) as u32,
            log_time: int(&m["log_time"]),
            publish_time: int(&m["publish_time"]),
            data: hex(&m["data"]),
        })
        .collect()
}
/// The generator's digest: SHA-256 over `<HIQQQ>` fields and data, in file order.
fn digest(messages: &[McapMessage]) -> String {
    let mut hash = Sha256::new();
    for m in messages {
        hash.update(m.channel_id.to_le_bytes());
        hash.update(m.sequence.to_le_bytes());
        hash.update(m.log_time.to_le_bytes());
        hash.update(m.publish_time.to_le_bytes());
        hash.update((m.data.len() as u64).to_le_bytes());
        hash.update(&m.data);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
/// Outer records as (opcode, start, end) byte ranges.
fn frames(bytes: &[u8]) -> Vec<(u8, usize, usize)> {
    let mut pos = 8;
    let mut result = Vec::new();
    while pos < bytes.len() - 8 {
        let n = u64::from_le_bytes(bytes[pos + 1..pos + 9].try_into().unwrap()) as usize;
        result.push((bytes[pos], pos, pos + 9 + n));
        pos += 9 + n;
    }
    result
}
fn parts(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
    frames(bytes)
        .into_iter()
        .map(|(op, start, end)| (op, bytes[start + 9..end].to_vec()))
        .collect()
}
fn append(out: &mut Vec<u8>, op: u8, data: &[u8]) {
    out.push(op);
    out.extend_from_slice(&(data.len() as u64).to_le_bytes());
    out.extend_from_slice(data);
}
/// A complete file from data records, with no summary and every CRC absent
/// (zero), so a structural check rather than a checksum must catch a change.
fn file(records: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut out = MCAP_MAGIC.to_vec();
    for (op, data) in records {
        append(&mut out, *op, data);
    }
    append(&mut out, 0x0f, &[0; 4]);
    append(&mut out, 2, &[0; 20]);
    out.extend_from_slice(&MCAP_MAGIC);
    out
}
fn data_records(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
    parts(bytes)
        .into_iter()
        .take_while(|(op, _)| *op != 0x0f)
        .collect()
}
fn archive(bytes: &[u8]) -> neuradix_record::Result<McapArchive> {
    McapArchive::from_reader(bytes, McapImportLimits::default())
}

/// A decoded chunk body: times, sizes, CRC, compression and stored records.
#[derive(Clone)]
struct ChunkBody {
    start: u64,
    end: u64,
    uncompressed_size: u64,
    crc: u32,
    compression: Vec<u8>,
    stored: Vec<u8>,
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
impl ChunkBody {
    fn parse(body: &[u8]) -> Self {
        let n = u32_at(body, 28) as usize;
        let compression = body[32..32 + n].to_vec();
        let len = u64_at(body, 32 + n) as usize;
        assert_eq!(body.len(), 40 + n + len);
        Self {
            start: u64_at(body, 0),
            end: u64_at(body, 8),
            uncompressed_size: u64_at(body, 16),
            crc: u32_at(body, 24),
            compression,
            stored: body[40 + n..].to_vec(),
        }
    }
    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.start.to_le_bytes());
        out.extend_from_slice(&self.end.to_le_bytes());
        out.extend_from_slice(&self.uncompressed_size.to_le_bytes());
        out.extend_from_slice(&self.crc.to_le_bytes());
        out.extend_from_slice(&(self.compression.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.compression);
        out.extend_from_slice(&(self.stored.len() as u64).to_le_bytes());
        out.extend_from_slice(&self.stored);
        out
    }
}
fn lz4_decode(stored: &[u8], size: usize) -> Vec<u8> {
    use std::io::Read;
    let mut out = Vec::new();
    lz4::Decoder::new(stored)
        .unwrap()
        .read_to_end(&mut out)
        .unwrap();
    assert_eq!(out.len(), size);
    out
}
fn lz4_encode(plain: &[u8]) -> Vec<u8> {
    let mut encoder = lz4::EncoderBuilder::new().build(Vec::new()).unwrap();
    encoder.write_all(plain).unwrap();
    let (compressed, result) = encoder.finish();
    result.unwrap();
    compressed
}

/// The data records of `name` with every chunk's CRC removed, and the index of
/// the first chunk, whose body a case then edits.
fn editable(name: &str) -> (Vec<(u8, Vec<u8>)>, usize) {
    let mut records = data_records(&fixture(name));
    for (op, body) in &mut records {
        if *op == 6 {
            let mut chunk = ChunkBody::parse(body);
            chunk.crc = 0;
            *body = chunk.encode();
        }
    }
    let first = records.iter().position(|(op, _)| *op == 6).unwrap();
    (records, first)
}

fn run(case: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "exchange_child", "--nocapture"])
        .env("NEURADIX_EXCHANGE_CASE", case)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "{case}");
            break;
        }
        if Instant::now() >= end {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("exchange deadline: {case}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
macro_rules! case {
    ($name:ident) => {
        #[test]
        fn $name() {
            run(stringify!($name));
        }
    };
}
case!(representative_contents);
case!(representative_exact_limits);
case!(every_truncation_is_refused);
case!(every_flip_is_refused_with_a_data_crc);
case!(without_a_data_crc_no_flip_changes_a_message);
case!(malformed_lengths_inside_chunks);
case!(removed_chunks_are_caught_by_what_the_file_records);
case!(dense_message_indexes_are_bounded_by_the_record_cap);
case!(unsupported_compression_is_refused_before_any_message);
case!(round_trip_preserves_everything_supported);
case!(failed_import_never_finishes_an_export);
case!(failed_sink_never_finishes_an_export);

#[test]
fn exchange_child() {
    let Ok(case) = std::env::var("NEURADIX_EXCHANGE_CASE") else {
        return;
    };
    let e = expected();
    match case.as_str() {
        "representative_contents" => check_contents(&e),
        "representative_exact_limits" => check_exact_limits(),
        "every_truncation_is_refused" => {
            for name in SUPPORTED {
                let bytes = fixture(name);
                for end in 0..bytes.len() {
                    assert!(archive(&bytes[..end]).is_err(), "{name} prefix {end}");
                    assert!(
                        import_mcap(&bytes[..end], McapImportLimits::default(), |_| Ok(()))
                            .is_err(),
                        "{name} streamed prefix {end}"
                    );
                }
            }
        }
        "every_flip_is_refused_with_a_data_crc" => {
            for name in DATA_CRC {
                let bytes = fixture(name);
                for at in 0..bytes.len() {
                    for mask in [0x01, 0x80, 0xff] {
                        let mut corrupt = bytes.clone();
                        corrupt[at] ^= mask;
                        assert!(archive(&corrupt).is_err(), "{name} byte {at} ^ {mask:#x}");
                    }
                }
            }
        }
        "without_a_data_crc_no_flip_changes_a_message" => without_a_data_crc(&e),
        "malformed_lengths_inside_chunks" => malformed_lengths(),
        "removed_chunks_are_caught_by_what_the_file_records" => removed_chunks(&e),
        "dense_message_indexes_are_bounded_by_the_record_cap" => dense_message_indexes(),
        "unsupported_compression_is_refused_before_any_message" => unsupported_compression(),
        "round_trip_preserves_everything_supported" => {
            for name in SUPPORTED {
                let (output, summary) = round_trip(&fixture(name), Vec::new()).unwrap();
                assert_eq!(summary.stats().messages, 60, "{name}");
                let copy = archive(&output).unwrap();
                let s = copy.summary();
                assert_eq!(s.header().profile, "", "{name}");
                assert_eq!(s.header().library, "neuradix-record/0.0.1", "{name}");
                assert_eq!(s.schemas(), &expected_schemas(&e), "{name}");
                assert_eq!(s.channels(), &expected_channels(&e), "{name}");
                let metadata: Vec<_> = s.metadata().values().cloned().collect();
                let mut want = expected_metadata(&e);
                want.sort_by(|a, b| a.name.cmp(&b.name));
                assert_eq!(metadata, want, "{name}");
                assert_eq!(copy.messages(), expected_messages(&e), "{name}");
                assert_eq!(
                    digest(copy.messages()),
                    e["message_digest"].as_str().unwrap()
                );
                // The source's indexes describe its own layout; the copy has
                // only the Statistics the writer computes for itself.
                let opcodes: Vec<_> = copy.auxiliary().iter().map(|a| a.opcode).collect();
                assert_eq!(opcodes, [0x0b], "{name}");
                assert_eq!(s.channel_message_counts()[&8], 0, "{name}");
            }
        }
        "failed_import_never_finishes_an_export" => {
            for name in ["representative-lz4", "representative-unchunked"] {
                let bytes = fixture(name);
                for end in 0..bytes.len() {
                    let error = round_trip(&bytes[..end], Vec::new()).unwrap_err();
                    let partial = error.1.expect("aborted output");
                    assert!(archive(&partial).is_err(), "{name} prefix {end}");
                }
                let mut corrupt = bytes.clone();
                let n = corrupt.len();
                corrupt[n - 30] ^= 1;
                let error = round_trip(&corrupt, Vec::new()).unwrap_err();
                assert!(archive(&error.1.unwrap()).is_err());
            }
        }
        "failed_sink_never_finishes_an_export" => {
            let bytes = fixture("representative-lz4");
            let (complete, _) = round_trip(&bytes, Vec::new()).unwrap();
            // Every limit up to the complete length fails; at the complete
            // length every byte was accepted but the final flush failed, so the
            // writer still reports failure and the caller must not publish.
            // The sink keeps what it accepted where the test can read it,
            // also after a failed `finish` has consumed the writer.
            for limit in 0..=complete.len() {
                let written = Rc::new(RefCell::new(Vec::new()));
                let sink = FailAfter {
                    bytes: Rc::clone(&written),
                    left: limit,
                };
                let (error, _) = round_trip(&bytes, sink).unwrap_err();
                assert!(
                    matches!(
                        error,
                        RecordError::McapWrite(_) | RecordError::McapWriterFailed
                    ),
                    "sink limit {limit}: {error}"
                );
                let partial = written.borrow();
                assert_eq!(partial.len(), limit, "the sink took all it would");
                assert_eq!(partial[..], complete[..limit]);
                if limit < complete.len() {
                    assert!(archive(&partial).is_err(), "sink limit {limit}");
                }
            }
            let written = Rc::new(RefCell::new(Vec::new()));
            let sink = FailAfter {
                bytes: Rc::clone(&written),
                left: complete.len() + 1,
            };
            round_trip(&bytes, sink).unwrap();
            assert_eq!(*written.borrow(), complete);
        }
        other => panic!("unknown case {other}"),
    }
}

fn check_contents(e: &Value) {
    let schemas = expected_schemas(e);
    let channels = expected_channels(e);
    let metadata = expected_metadata(e);
    let messages = expected_messages(e);
    assert_eq!(messages.len(), 60);
    assert_eq!(digest(&messages), e["message_digest"].as_str().unwrap());
    let counts: BTreeMap<u16, u64> = e["channel_message_counts"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.parse().unwrap(), int(v)))
        .collect();
    for name in SUPPORTED {
        let variant = &e["variants"][name];
        assert!(variant["supported"].as_bool().unwrap());
        let bytes = fixture(name);
        assert_eq!(bytes.len() as u64, int(&variant["bytes"]), "{name}");
        let a = archive(&bytes).unwrap();
        let s = a.summary();
        assert_eq!(s.header().profile, e["header"]["profile"].as_str().unwrap());
        assert_eq!(s.header().library, e["header"]["library"].as_str().unwrap());
        assert_eq!(s.schemas(), &schemas, "{name}");
        assert_eq!(s.channels(), &channels, "{name}");
        let mut want = metadata.clone();
        want.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(s.metadata().values().cloned().collect::<Vec<_>>(), want);
        assert_eq!(a.messages(), messages, "{name}");
        assert_eq!(s.channel_message_counts(), &counts, "{name}");
        assert_eq!(s.stats().messages, 60);
        assert_eq!(s.stats().chunks, int(&variant["chunks"]), "{name}");
        assert_eq!(s.stats().input_bytes, bytes.len() as u64);
        // Index and statistics bodies are preserved, in order, opaquely.
        let auxiliary: Vec<_> = parts(&bytes)
            .into_iter()
            .filter(|(op, _)| matches!(op, 7 | 8 | 0x0a | 0x0b | 0x0d | 0x0e))
            .collect();
        let preserved: Vec<_> = a
            .auxiliary()
            .iter()
            .map(|r| (r.opcode, r.data.clone()))
            .collect();
        assert_eq!(preserved, auxiliary, "{name}");
        // Unknown schema languages and message encodings are kept, not decoded:
        // the legacy one-timestamp projection refuses them explicitly.
        assert!(matches!(
            a.try_into_recording(),
            Err(RecordError::UnsupportedMcap(_))
        ));
        // Streaming delivers the same definitions and messages, in file order.
        let mut seen_messages = Vec::new();
        let mut seen_schemas = Vec::new();
        let mut seen_channels = Vec::new();
        let mut seen_metadata = Vec::new();
        let mut first = None;
        let summary = import_mcap(&bytes[..], McapImportLimits::default(), |event| {
            first.get_or_insert(matches!(event.kind, McapEventKind::Header(_)));
            match event.kind {
                McapEventKind::Schema(s) => seen_schemas.push(s.clone()),
                McapEventKind::Channel(c) => seen_channels.push(c.clone()),
                McapEventKind::Metadata(m) => seen_metadata.push(m.clone()),
                McapEventKind::Message(m) => seen_messages.push(McapMessage {
                    channel_id: m.channel_id,
                    sequence: m.sequence,
                    log_time: m.log_time,
                    publish_time: m.publish_time,
                    data: m.data.to_vec(),
                }),
                _ => {}
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(first, Some(true));
        assert_eq!(seen_messages, messages, "{name}");
        assert_eq!(seen_schemas, schemas.values().cloned().collect::<Vec<_>>());
        assert_eq!(
            seen_channels,
            channels.values().cloned().collect::<Vec<_>>()
        );
        assert_eq!(seen_metadata, metadata, "{name}");
        assert_eq!(summary.channel_message_counts(), &counts);
    }
}

/// The largest record body, outer or inside a decoded chunk: the record cap
/// applies to both.
fn largest_record(bytes: &[u8]) -> usize {
    let mut largest = 0;
    for (op, body) in parts(bytes) {
        largest = largest.max(body.len());
        if op == 6 {
            let chunk = ChunkBody::parse(&body);
            let plain = if chunk.compression == b"lz4" {
                lz4_decode(&chunk.stored, chunk.uncompressed_size as usize)
            } else {
                chunk.stored
            };
            let mut pos = 0;
            while pos < plain.len() {
                let n = u64_at(&plain, pos + 1) as usize;
                largest = largest.max(n);
                pos += 9 + n;
            }
        }
    }
    largest
}

/// Records (outer, chunk envelopes included, and inner), chunks, decoded
/// bytes and the largest decoded chunk, counted by this file's own parser.
fn counted(bytes: &[u8]) -> (u64, u64, u64, usize) {
    let (mut records, mut chunks, mut decoded, mut largest) = (0, 0, 0, 0);
    for (op, body) in parts(bytes) {
        records += 1;
        if op == 6 {
            let chunk = ChunkBody::parse(&body);
            let plain = if chunk.compression == b"lz4" {
                lz4_decode(&chunk.stored, chunk.uncompressed_size as usize)
            } else {
                chunk.stored
            };
            chunks += 1;
            decoded += plain.len() as u64;
            largest = largest.max(plain.len());
            let mut pos = 0;
            while pos < plain.len() {
                records += 1;
                pos += 9 + u64_at(&plain, pos + 1) as usize;
            }
        }
    }
    (records, chunks, decoded, largest)
}

/// Count limits come from the fixture's own parse. The state and retained
/// charges are Neuradix's accounting policy, so their boundaries are taken
/// from its reported totals.
fn check_exact_limits() {
    for name in SUPPORTED {
        let bytes = fixture(name);
        let limits = McapImportLimits::default();
        let a = archive(&bytes).unwrap();
        let stats = a.summary().stats().clone();
        let (records, chunks, decoded, largest_chunk) = counted(&bytes);
        assert_eq!(
            (
                stats.records,
                stats.chunks,
                stats.decoded_bytes,
                stats.largest_chunk_bytes
            ),
            (records, chunks, decoded, largest_chunk),
            "{name}: Neuradix's counts against the fixture's"
        );
        let retained = a.retained_bytes() as usize;
        let largest_record = largest_record(&bytes);
        let mut accept = vec![
            limits.with_input_bytes(bytes.len() as u64).unwrap(),
            limits.with_records(stats.records).unwrap(),
            limits.with_messages(60).unwrap(),
            limits.with_channels(8).unwrap(),
            limits.with_schemas(5).unwrap(),
            limits.with_message_bytes(1500).unwrap(),
            limits.with_record_bytes(largest_record).unwrap(),
            limits.with_state_bytes(stats.state_bytes as usize).unwrap(),
            limits.with_retained_bytes(retained).unwrap(),
        ];
        let mut refuse = vec![
            limits.with_input_bytes(bytes.len() as u64 - 1).unwrap(),
            limits.with_records(stats.records - 1).unwrap(),
            limits.with_messages(59).unwrap(),
            limits.with_channels(7).unwrap(),
            limits.with_schemas(4).unwrap(),
            limits.with_message_bytes(1499).unwrap(),
            limits.with_record_bytes(largest_record - 1).unwrap(),
            limits
                .with_state_bytes(stats.state_bytes as usize - 1)
                .unwrap(),
            limits.with_retained_bytes(retained - 1).unwrap(),
        ];
        if stats.chunks > 0 {
            accept.push(limits.with_chunk_bytes(stats.largest_chunk_bytes).unwrap());
            accept.push(limits.with_decoded_bytes(stats.decoded_bytes).unwrap());
            refuse.push(
                limits
                    .with_chunk_bytes(stats.largest_chunk_bytes - 1)
                    .unwrap(),
            );
            refuse.push(limits.with_decoded_bytes(stats.decoded_bytes - 1).unwrap());
        }
        for policy in accept {
            McapArchive::from_reader(&bytes[..], policy).unwrap();
        }
        for policy in refuse {
            let error = McapArchive::from_reader(&bytes[..], policy).unwrap_err();
            assert!(
                matches!(error, RecordError::ImportLimit { .. }),
                "{name}: {error}"
            );
        }
    }
}

fn without_a_data_crc(e: &Value) {
    for name in [
        "representative-lz4-default-crc",
        "representative-lz4-streamed",
    ] {
        assert!(!e["variants"][name]["data_crc"].as_bool().unwrap());
        without_a_data_crc_in(name);
    }
}
fn without_a_data_crc_in(name: &str) {
    let bytes = fixture(name);
    let good = archive(&bytes).unwrap();
    let frames = frames(&bytes);
    let mut accepted = BTreeMap::<u8, usize>::new();
    for at in 0..bytes.len() {
        for mask in [0x01, 0x80, 0xff] {
            let mut corrupt = bytes.clone();
            corrupt[at] ^= mask;
            let Ok(a) = archive(&corrupt) else { continue };
            // Messages and definitions live in chunks, which carry a CRC: no
            // accepted change may touch them.
            assert_eq!(a.messages(), good.messages(), "byte {at} ^ {mask:#x}");
            assert_eq!(a.summary().schemas(), good.summary().schemas());
            assert_eq!(a.summary().channels(), good.summary().channels());
            let op = frames
                .iter()
                .find(|(_, start, end)| (*start..*end).contains(&at))
                .map(|f| f.0)
                .unwrap_or(0);
            // Only the header, message indexes, named metadata and chunk bytes
            // that do not alter the decoded chunk are outside every checksum.
            assert!(
                matches!(op, 0x01 | 0x06 | 0x07 | 0x0c),
                "byte {at} (opcode {op:#x}) ^ {mask:#x} accepted"
            );
            *accepted.entry(op).or_default() += 1;
        }
    }
    eprintln!("{name}: accepted flips without a data CRC, by opcode: {accepted:?}");
}

/// Removing a whole chunk is caught by a data CRC or by Statistics. A file
/// that records neither cannot show the loss to any reader; Neuradix then
/// reports exactly the messages that are present, never more.
fn removed_chunks(e: &Value) {
    let messages = expected_messages(e);
    for name in [
        "representative-raw",
        "representative-lz4",
        "representative-lz4-default-crc",
        "representative-lz4-streamed",
    ] {
        let bytes = fixture(name);
        let frames = frames(&bytes);
        let chunks: Vec<_> = frames.iter().filter(|f| f.0 == 6).collect();
        for (n, (_, start, end)) in chunks.iter().enumerate() {
            let start = *start;
            let mut cut = bytes[..start].to_vec();
            cut.extend_from_slice(&bytes[*end..]);
            let records = e["variants"][name]["summary"].as_bool().unwrap();
            let crc = e["variants"][name]["data_crc"].as_bool().unwrap();
            match archive(&cut) {
                Err(_) => {}
                Ok(a) => {
                    assert!(
                        !records && !crc,
                        "{name}: chunk {n} removed and accepted although the file records it"
                    );
                    // Exactly the surviving messages, in order: the removed
                    // chunk's messages are missing and nothing else changes.
                    let removed = messages_in_chunk(&bytes[start + 9..*end]);
                    assert!(removed > 0);
                    let kept = a.messages();
                    assert_eq!(kept.len(), messages.len() - removed, "{name}: chunk {n}");
                    assert_eq!(a.summary().stats().messages, kept.len() as u64);
                    let mut rest = messages.iter();
                    for m in kept {
                        assert!(
                            rest.any(|x| x == m),
                            "{name}: chunk {n} reordered or altered"
                        );
                    }
                }
            }
        }
    }
}
fn messages_in_chunk(body: &[u8]) -> usize {
    let chunk = ChunkBody::parse(body);
    let plain = if chunk.compression == b"lz4" {
        lz4_decode(&chunk.stored, chunk.uncompressed_size as usize)
    } else {
        chunk.stored
    };
    let (mut pos, mut count) = (0, 0);
    while pos < plain.len() {
        count += usize::from(plain[pos] == 5);
        pos += 9 + u64_at(&plain, pos + 1) as usize;
    }
    count
}

/// A chunk can index more messages of one channel than the per-map entries
/// cap. Message-index arrays are bounded by the record cap instead.
fn dense_message_indexes() {
    let base = data_records(&fixture("representative-raw"));
    let with_index = |entries: usize, extra: usize| {
        let mut body = 1u16.to_le_bytes().to_vec();
        body.extend_from_slice(&((entries * 16 + extra) as u32).to_le_bytes());
        for i in 0..entries as u64 {
            body.extend_from_slice(&i.to_le_bytes());
            body.extend_from_slice(&(i * 31).to_le_bytes());
        }
        body.extend(std::iter::repeat_n(0, extra));
        let mut records = base.clone();
        records.push((7, body.clone()));
        (file(&records), body)
    };
    for entries in [4096, 4097, 65_536, 65_537, 200_000] {
        let (bytes, body) = with_index(entries, 0);
        let a = archive(&bytes).unwrap_or_else(|e| panic!("{entries} entries: {e}"));
        let index = a.auxiliary().iter().rfind(|r| r.opcode == 7).unwrap();
        assert_eq!(index.data, body, "{entries} entries preserved");
        assert_eq!(a.messages().len(), 60);
        // The entries cap no longer applies to these arrays at all: two is
        // the largest map elsewhere in this file.
        McapArchive::from_reader(
            &bytes[..],
            McapImportLimits::default().with_entries(2).unwrap(),
        )
        .unwrap();
    }
    // The record cap still bounds them, at equality and one byte beyond.
    let (bytes, body) = with_index(4097, 0);
    let exact = McapImportLimits::default()
        .with_record_bytes(body.len())
        .unwrap();
    McapArchive::from_reader(&bytes[..], exact).unwrap();
    let error =
        McapArchive::from_reader(&bytes[..], exact.with_record_bytes(body.len() - 1).unwrap())
            .unwrap_err();
    assert!(
        matches!(
            error,
            RecordError::ImportLimit {
                kind: "record bytes",
                ..
            }
        ),
        "{error}"
    );
    // A partial entry is malformed.
    for extra in [1, 8, 15] {
        let (bytes, _) = with_index(10, extra);
        let error = archive(&bytes).unwrap_err().to_string();
        assert!(
            error.contains("message index is not a whole number of entries"),
            "{extra}: {error}"
        );
    }
}

fn malformed_lengths() {
    for name in ["representative-raw", "representative-lz4"] {
        let (records, first) = editable(name);
        // Control: with CRCs removed and no summary the file still imports.
        assert_eq!(archive(&file(&records)).unwrap().messages().len(), 60);
        let chunk = ChunkBody::parse(&records[first].1);
        let lz4 = chunk.compression == b"lz4";
        let plain = if lz4 {
            lz4_decode(&chunk.stored, chunk.uncompressed_size as usize)
        } else {
            chunk.stored.clone()
        };
        let with = |edit: &dyn Fn(&mut ChunkBody, &mut Vec<u8>)| {
            let mut chunk = chunk.clone();
            let mut plain = plain.clone();
            edit(&mut chunk, &mut plain);
            if lz4 {
                chunk.stored = lz4_encode(&plain);
            } else {
                chunk.stored = plain;
            }
            let mut records = records.clone();
            records[first].1 = chunk.encode();
            archive(&file(&records))
        };
        let refused = |what: &str, result: neuradix_record::Result<McapArchive>| {
            let error = match result {
                Ok(_) => panic!("{name}: {what} was accepted"),
                Err(error) => error,
            };
            assert!(
                matches!(
                    error,
                    RecordError::Mcap(_)
                        | RecordError::ImportLimit { .. }
                        | RecordError::UnsupportedMcap(_)
                        | RecordError::Io(_)
                ),
                "{name}: {what}: {error}"
            );
        };
        // Control for the editing path itself.
        assert!(with(&|_, _| {}).is_ok());
        // The first inner record's length field, at offset 1 of the plain chunk.
        let first_len = u64_at(&plain, 1);
        for (what, value) in [
            ("inner length + 1", first_len + 1),
            ("inner length - 1", first_len - 1),
            ("inner length past the chunk", plain.len() as u64),
            ("inner length u64::MAX", u64::MAX),
            ("inner length 2^63", 1 << 63),
            ("inner length zero", 0),
        ] {
            refused(
                what,
                with(&|_, p| p[1..9].copy_from_slice(&value.to_le_bytes())),
            );
        }
        // An inner message cut below its fixed 22-byte header.
        let message = {
            let mut pos = 0;
            loop {
                if plain[pos] == 5 {
                    break pos;
                }
                pos += 9 + u64_at(&plain, pos + 1) as usize;
            }
        };
        refused(
            "message shorter than its header",
            with(&|_, p| {
                let n = u64_at(p, message + 1) as usize;
                p.drain(message + 9 + 10..message + 9 + n);
                p[message + 1..message + 9].copy_from_slice(&10u64.to_le_bytes());
            }),
        );
        // The chunk's declared sizes disagree with its contents.
        for (what, delta) in [
            ("uncompressed size + 1", 1i64),
            ("uncompressed size - 1", -1),
        ] {
            refused(
                what,
                with(&|c, _| {
                    c.uncompressed_size = (c.uncompressed_size as i64 + delta) as u64;
                }),
            );
        }
        for size in [0, u64::MAX, 1 << 40] {
            refused(
                "absurd uncompressed size",
                with(&|c, _| c.uncompressed_size = size),
            );
        }
        // The stored-records length field itself is wrong.
        for delta in [1i64, -1] {
            let mut records = records.clone();
            let mut body = chunk.encode();
            let at = 32 + chunk.compression.len();
            let n = u64_at(&body, at) as i64 + delta;
            body[at..at + 8].copy_from_slice(&(n as u64).to_le_bytes());
            records[first].1 = body;
            refused("stored length", archive(&file(&records)));
        }
        // Message-time bounds must match the messages actually present.
        refused("chunk start time", with(&|c, _| c.start += 1));
        refused("chunk end time", with(&|c, _| c.end -= 1));
        if lz4 {
            // An LZ4 block length beyond the frame's maximum, and one of zero.
            let flags = chunk.stored[4];
            let block = 7 + if flags & 0x08 != 0 { 8 } else { 0 };
            for value in [0x0080_0000u32, 0x7fff_ffff, 0] {
                let mut c = chunk.clone();
                c.stored[block..block + 4].copy_from_slice(&value.to_le_bytes());
                let mut records = records.clone();
                records[first].1 = c.encode();
                refused("LZ4 block length", archive(&file(&records)));
            }
            lz4_advertised_sizes(&plain, &with);
        }
    }
    oversized_record_lengths();
    // A message index whose array length overruns its record.
    let (mut records, _) = editable("representative-raw");
    let index = records.iter().position(|(op, _)| *op == 7).unwrap();
    records[index].1[2..6].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(archive(&file(&records)).is_err());
}

/// An edit to the first chunk and its decoded records.
type ChunkEdit<'a> = &'a dyn Fn(&mut ChunkBody, &mut Vec<u8>);

/// An LZ4 chunk's output is reserved only for a size its blocks can hold, and
/// a frame that ends early is malformed rather than an I/O error.
fn lz4_advertised_sizes(
    plain: &[u8],
    with: &dyn Fn(ChunkEdit) -> neuradix_record::Result<McapArchive>,
) {
    // Walk the re-encoded frame independently: count its blocks and find
    // the most any of them could decode to.
    let stored = lz4_encode(plain);
    let block_max = match (stored[5] >> 4) & 7 {
        4 => 64u64 << 10,
        5 => 256 << 10,
        6 => 1 << 20,
        _ => 4 << 20,
    };
    let mut at = 7 + if stored[4] & 0x08 != 0 { 8 } else { 0 };
    let (mut blocks, mut compressed) = (0u64, 0u64);
    loop {
        let word = u32_at(&stored, at);
        if word == 0 {
            break;
        }
        blocks += 1;
        compressed += u64::from(word & 0x8000_0000 == 0);
        at += 4 + (word & 0x7fff_ffff) as usize + if stored[4] & 0x10 != 0 { 4 } else { 0 };
    }
    assert!(compressed > 0, "the chunk compresses");
    let error = |size: u64| match with(&|c, _| c.uncompressed_size = size) {
        Ok(_) => panic!("advertised size {size} was accepted"),
        Err(error) => error.to_string(),
    };
    let short = error(plain.len() as u64 + 1);
    assert!(
        short.contains("decoded chunk shorter than advertised"),
        "{short}"
    );
    let over = error(blocks * block_max + 1);
    assert!(
        over.contains("LZ4 blocks cannot hold the advertised chunk size"),
        "{over}"
    );
}

/// Any declared record length over the configured cap is the record-bytes
/// policy refusal, before anything that size is allocated: MCAP lengths are
/// u64 and records may be extended, so even a length above the 64 MiB
/// ceiling, or a long DataEnd or Footer, is not malformed in itself.
fn oversized_record_lengths() {
    let bytes = fixture("representative-unchunked");
    let records = data_records(&bytes);
    let message = records.iter().position(|(op, _)| *op == 5).unwrap();
    let at = |opcode: u8| {
        frames(&bytes)
            .into_iter()
            .filter(|(op, _, _)| *op == opcode)
            .map(|(_, start, _)| start)
            .next()
            .unwrap()
    };
    assert_eq!(frames(&bytes)[message].1, at(5));
    let refused = |what: &str, at: usize, len: u64| {
        let mut b = bytes.clone();
        b[at + 1..at + 9].copy_from_slice(&len.to_le_bytes());
        let error = archive(&b).map(|_| ()).unwrap_err();
        assert!(
            matches!(
                error,
                RecordError::ImportLimit {
                    kind: "record bytes",
                    limit: 4_194_304,
                }
            ),
            "{what} length {len}: {error}"
        );
    };
    for len in [(4 << 20) + 1, 64 << 20, (64 << 20) + 1, 1 << 62, u64::MAX] {
        refused("message", at(5), len);
    }
    for (what, opcode) in [("DataEnd", 0x0f), ("Footer", 0x02)] {
        for len in [(4 << 20) + 1, 1 << 62] {
            refused(what, at(opcode), len);
        }
    }
}

fn unsupported_compression() {
    // The independent zstd file: refused at its first chunk, before any message.
    let bytes = fixture("representative-zstd");
    let mut messages = 0;
    let error = import_mcap(&bytes[..], McapImportLimits::default(), |event| {
        messages += usize::from(matches!(event.kind, McapEventKind::Message(_)));
        Ok(())
    })
    .unwrap_err();
    assert!(
        matches!(error, RecordError::UnsupportedMcap(m) if m.contains("compression")),
        "{error}"
    );
    assert_eq!(messages, 0);
    assert!(archive(&bytes).is_err());
    // Other compression names over valid stored records, with no CRC to catch
    // them first: each is refused by name, never guessed or skipped.
    let (records, first) = editable("representative-raw");
    let chunk = ChunkBody::parse(&records[first].1);
    for compression in ["bz2", "LZ4", "lz4 ", "zstd", "none", "gzip", "\0"] {
        let mut c = chunk.clone();
        c.compression = compression.as_bytes().to_vec();
        let mut records = records.clone();
        records[first].1 = c.encode();
        let error = archive(&file(&records)).unwrap_err();
        assert!(
            matches!(error, RecordError::UnsupportedMcap(m) if m.contains("compression")),
            "{compression:?}: {error}"
        );
    }
    // A raw chunk relabelled as LZ4 is not a valid frame: refused, not guessed.
    let mut c = chunk.clone();
    c.compression = b"lz4".to_vec();
    let mut records = records.clone();
    records[first].1 = c.encode();
    assert!(archive(&file(&records)).is_err());
}

/// A sink that accepts `left` more bytes, then fails every write and flush.
/// What it accepted stays readable through the shared buffer.
#[derive(Debug)]
struct FailAfter {
    bytes: Rc<RefCell<Vec<u8>>>,
    left: usize,
}
impl Write for FailAfter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.left == 0 && !data.is_empty() {
            return Err(io::Error::other("injected sink failure"));
        }
        let n = data.len().min(self.left);
        self.bytes.borrow_mut().extend_from_slice(&data[..n]);
        self.left -= n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.left == 0 {
            return Err(io::Error::other("injected flush failure"));
        }
        Ok(())
    }
}

type RoundTrip<W> = Result<(W, neuradix_record::McapImportSummary), (RecordError, Option<W>)>;

/// Stream a file into a new export, finishing it only after a complete,
/// successful import; otherwise the provisional output is aborted and returned.
fn round_trip<W: Write>(input: &[u8], sink: W) -> RoundTrip<W> {
    let mut sink = Some(sink);
    let mut writer: Option<McapStreamWriter<W>> = None;
    let limits = McapWriteLimits::default();
    let result = import_mcap(input, McapImportLimits::default(), |event| {
        match event.kind {
            McapEventKind::Header(h) => {
                writer = Some(McapStreamWriter::new(
                    sink.take().unwrap(),
                    &McapHeader {
                        profile: h.profile.clone(),
                        library: "neuradix-record/0.0.1".into(),
                    },
                    limits,
                )?);
            }
            McapEventKind::Schema(s) => writer.as_mut().unwrap().schema(s)?,
            McapEventKind::Channel(c) => writer.as_mut().unwrap().channel(c)?,
            McapEventKind::Metadata(m) => writer.as_mut().unwrap().metadata(m)?,
            McapEventKind::Message(m) => writer.as_mut().unwrap().message(m)?,
            McapEventKind::Auxiliary { .. } => {}
        }
        Ok(())
    });
    match (result, writer) {
        (Ok(summary), Some(writer)) => match writer.finish() {
            Ok(output) => Ok((output, summary)),
            Err(error) => Err((error, None)),
        },
        (Ok(_), None) => unreachable!("a successful import has a header"),
        (Err(error), Some(writer)) => Err((error, Some(writer.abort()))),
        (Err(error), None) => Err((error, sink)),
    }
}
