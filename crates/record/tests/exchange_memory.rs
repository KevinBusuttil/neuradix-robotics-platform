//! M02.09: the importer's fallible reservations refuse explicitly under a
//! memory budget.
//!
//! A budgeted global allocator refuses any allocation that would take this
//! process's live heap more than a set amount above where it stood when the
//! budget was armed, and records the peak. The tests refuse the archive's
//! payload copies and message list, a decoded LZ4 chunk, a new schema's data
//! and the legacy projection's record list: each must fail with an
//! [`std::io::ErrorKind::OutOfMemory`] I/O error and return nothing partial.
//! The archive's index copies and auxiliary list use the same fallible helpers
//! but are not refused separately here. A message index and a repeated schema
//! are never copied beyond what is kept.
//!
//! Some allocations have no fallible path: the vendor parser's read buffer
//! and parsed records, the `lz4` crate's decoder buffer, the projection's
//! manifest parse and this crate's own table entries. The importer admits
//! each first, with a probe that must succeed before the work starts. The
//! late cases spend the budget just before a record larger than any before
//! it, a metadata map, an LZ4 chunk, a new schema's table entry, a summary
//! offset and the manifest parse, and sweep the room left from none to more
//! than the work needs. Every room must end in an explicit refusal or the
//! full success, never an abort, so an estimate whose probe, with its 64 KiB
//! of slack, is too small for the work fails as surely as a missing probe. A
//! shortfall the slack covers is not detected: dropping the LZ4 decoder's
//! 32 KiB from the chunk estimate failed no test. They run in a child process,
//! because an abort ends the process. A message is not probed: it allocates
//! nothing but a malformed one's error text (residuals in
//! WP-A06-MCAP-Exchange-Qualification.md).
//! Workloads are built before the budget is armed, and the tests run one at a
//! time because the budget is global.
//!
//! liblz4's own allocations use the C allocator and are not seen here. Their
//! mapping to the same error is unit-tested on liblz4's error text; under the
//! address-space sweep in `fixtures/memory.py` a cap reaches it only where
//! liblz4 itself runs out, which depends on binary layout.
use neuradix_record::{
    Channel, MCAP_MAGIC, McapArchive, McapChannel, McapEventKind, McapHeader, McapImportLimits,
    McapMessageRef, McapStreamWriter, McapWriteLimits, McapWriter, RecordError, RecordingManifest,
    SoftwareId, import_mcap,
};
use neuradix_time::{ClockDomain, Timestamp};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

/// The budget is process-wide, so the tests take turns.
static SERIAL: Mutex<()> = Mutex::new(());

static LIVE: AtomicUsize = AtomicUsize::new(0);
static CEILING: AtomicUsize = AtomicUsize::new(usize::MAX);
static REFUSED: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn admit(size: usize) -> bool {
    let live = LIVE.fetch_add(size, SeqCst) + size;
    if live > CEILING.load(SeqCst) {
        LIVE.fetch_sub(size, SeqCst);
        REFUSED.fetch_add(1, SeqCst);
        return false;
    }
    PEAK.fetch_max(live, SeqCst);
    true
}
struct Budgeted;
unsafe impl GlobalAlloc for Budgeted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !admit(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: forwards the caller's layout contract to the system allocator.
        let ptr = unsafe { System.alloc(layout) };
        if ptr.is_null() {
            LIVE.fetch_sub(layout.size(), SeqCst);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr/layout come from the matching System allocation above.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), SeqCst);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let old = layout.size();
        if new_size > old && !admit(new_size - old) {
            return std::ptr::null_mut();
        }
        // SAFETY: ptr/layout come from this allocator; new_size is the caller's.
        let moved = unsafe { System.realloc(ptr, layout, new_size) };
        if moved.is_null() {
            if new_size > old {
                LIVE.fetch_sub(new_size - old, SeqCst);
            }
        } else if new_size < old {
            LIVE.fetch_sub(old - new_size, SeqCst);
        }
        moved
    }
}
#[global_allocator]
static GLOBAL: Budgeted = Budgeted;

/// 24 MiB of payload in 384 messages of 64 KiB, in a caller-owned buffer.
fn workload() -> Vec<u8> {
    let mut writer = McapStreamWriter::new(
        Vec::new(),
        &McapHeader {
            profile: "constrained".into(),
            library: "exchange_memory".into(),
        },
        McapWriteLimits::default(),
    )
    .unwrap();
    writer
        .channel(&McapChannel {
            id: 1,
            schema_id: 0,
            topic: "load".into(),
            message_encoding: "opaque".into(),
            metadata: BTreeMap::new(),
        })
        .unwrap();
    let payload = vec![0x5a; 64 << 10];
    for i in 0..384u32 {
        writer
            .message(McapMessageRef {
                channel_id: 1,
                sequence: i,
                log_time: u64::from(i),
                publish_time: u64::from(i),
                data: &payload,
            })
            .unwrap();
    }
    writer.finish().unwrap()
}

fn out_of_memory<T>(result: neuradix_record::Result<T>) -> bool {
    matches!(result, Err(RecordError::Io(e)) if e.kind() == std::io::ErrorKind::OutOfMemory)
}

#[test]
fn an_archive_over_budget_is_refused_while_streaming_completes() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let input = workload();
    let limits = McapImportLimits::default()
        .with_retained_bytes(1 << 30)
        .unwrap();
    // Control: with no budget the archive holds every message.
    let control = McapArchive::from_reader(&input[..], limits).unwrap();
    assert_eq!(control.messages().len(), 384);
    drop(control);

    // Arm: 8 MiB above the current live heap, a third of what the archive copies.
    CEILING.store(LIVE.load(SeqCst) + (8 << 20), SeqCst);
    let refused = McapArchive::from_reader(&input[..], limits);
    let before = REFUSED.load(SeqCst);
    let mut messages = 0u32;
    let streamed = import_mcap(&input[..], limits, |event| {
        if let McapEventKind::Message(m) = event.kind {
            assert_eq!((m.sequence, m.data.len()), (messages, 64 << 10));
            messages += 1;
        }
        Ok(())
    });
    let streaming_refusals = REFUSED.load(SeqCst) - before;
    CEILING.store(usize::MAX, SeqCst);

    let error = refused.expect_err("materialization must be refused under the budget");
    assert!(
        matches!(&error, RecordError::Io(e) if e.kind() == std::io::ErrorKind::OutOfMemory),
        "{error}"
    );
    assert!(before > 0, "the budget never refused an allocation");
    assert_eq!(streaming_refusals, 0);
    assert_eq!((messages, streamed.unwrap().stats().messages), (384, 384));
}

fn append(out: &mut Vec<u8>, op: u8, body: &[u8]) {
    out.push(op);
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    out.extend_from_slice(body);
}

/// The unchunked workload's messages in LZ4 chunks of 60 (3.75 MiB decoded),
/// with no CRCs, indexes or summary.
fn lz4_chunked(unchunked: &[u8]) -> Vec<u8> {
    let mut records = Vec::new();
    let mut pos = 8;
    while pos < unchunked.len() - 8 {
        let n = u64::from_le_bytes(unchunked[pos + 1..pos + 9].try_into().unwrap()) as usize;
        records.push((unchunked[pos], &unchunked[pos..pos + 9 + n]));
        pos += 9 + n;
    }
    let mut out = MCAP_MAGIC.to_vec();
    for (_, frame) in records.iter().filter(|(op, _)| matches!(op, 1 | 4)) {
        out.extend_from_slice(frame);
    }
    let messages: Vec<&[u8]> = records
        .iter()
        .filter(|(op, _)| *op == 5)
        .map(|(_, frame)| *frame)
        .collect();
    assert_eq!(messages.len(), 384);
    for (index, group) in messages.chunks(60).enumerate() {
        // Message i was logged at i: the chunk's time bounds are its first and last.
        let first = index as u64 * 60;
        let plain: Vec<u8> = group.concat();
        let mut encoder = lz4::EncoderBuilder::new().build(Vec::new()).unwrap();
        encoder.write_all(&plain).unwrap();
        let (stored, result) = encoder.finish();
        result.unwrap();
        let mut body = Vec::new();
        body.extend_from_slice(&first.to_le_bytes());
        body.extend_from_slice(&(first + group.len() as u64 - 1).to_le_bytes());
        body.extend_from_slice(&(plain.len() as u64).to_le_bytes());
        body.extend_from_slice(&0u32.to_le_bytes());
        body.extend_from_slice(&3u32.to_le_bytes());
        body.extend_from_slice(b"lz4");
        body.extend_from_slice(&(stored.len() as u64).to_le_bytes());
        body.extend_from_slice(&stored);
        append(&mut out, 6, &body);
    }
    append(&mut out, 0x0f, &[0; 4]);
    append(&mut out, 2, &[0; 20]);
    out.extend_from_slice(&MCAP_MAGIC);
    out
}

#[test]
fn a_decoded_chunk_that_does_not_fit_is_refused() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let input = lz4_chunked(&workload());
    let limits = McapImportLimits::default();
    let count = |input: &[u8]| {
        let mut messages = 0u32;
        let result = import_mcap(input, limits, |event| {
            if let McapEventKind::Message(m) = event.kind {
                assert_eq!((m.sequence, m.data.len()), (messages, 64 << 10));
                messages += 1;
            }
            Ok(())
        });
        (result.map(|summary| summary.stats().chunks), messages)
    };
    // Control: seven chunks, every message, with no budget.
    let (chunks, messages) = count(&input);
    assert_eq!((chunks.unwrap(), messages), (7, 384));

    // Each decoded chunk needs 3.75 MiB; allow 2 MiB above the live heap.
    let before = REFUSED.load(SeqCst);
    CEILING.store(LIVE.load(SeqCst) + (2 << 20), SeqCst);
    let (refused, messages) = count(&input);
    CEILING.store(usize::MAX, SeqCst);
    assert!(out_of_memory(refused), "the decoded chunk must be refused");
    assert_eq!(messages, 0, "no event before the first chunk was decoded");
    assert!(REFUSED.load(SeqCst) > before);
}

#[test]
fn message_and_record_lists_that_do_not_fit_are_refused() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    // A Neuradix-profile file of 200,000 one-byte records, as `record export`
    // writes it: the projection's record list is about 12 MiB.
    let manifest = RecordingManifest::builder("exchange_memory")
        .channel(Channel {
            id: 1,
            name: "load".into(),
            schema_id: "opaque".into(),
            clock_domain: "monotonic".into(),
            wire: None,
        })
        .build();
    let mut writer = McapWriter::new(Vec::new(), &manifest).unwrap();
    for i in 0..200_000u64 {
        let at = Timestamp::new(ClockDomain::Monotonic, i128::from(i));
        writer.write_record(1, i, at, &[i as u8]).unwrap();
    }
    let input = writer.finish().unwrap();
    let limits = McapImportLimits::default()
        .with_retained_bytes(1 << 30)
        .unwrap();
    let control = McapArchive::from_reader(&input[..], limits).unwrap();
    assert_eq!(
        control.try_into_recording().unwrap().records().len(),
        200_000
    );

    // The archive's own message list (about 11 MiB) does not fit either.
    let before = REFUSED.load(SeqCst);
    CEILING.store(LIVE.load(SeqCst) + (4 << 20), SeqCst);
    let materialized = McapArchive::from_reader(&input[..], limits);
    CEILING.store(usize::MAX, SeqCst);
    assert!(
        out_of_memory(materialized),
        "the message list must be refused"
    );
    assert!(REFUSED.load(SeqCst) > before);

    let archive = McapArchive::from_reader(&input[..], limits).unwrap();
    let before = REFUSED.load(SeqCst);
    CEILING.store(LIVE.load(SeqCst) + (4 << 20), SeqCst);
    let projected = archive.try_into_recording();
    CEILING.store(usize::MAX, SeqCst);
    assert!(out_of_memory(projected), "the record list must be refused");
    assert!(REFUSED.load(SeqCst) > before);
}

/// The highest live heap above `base` while `run` runs.
fn growth<T>(run: impl FnOnce() -> T) -> (T, usize) {
    let base = LIVE.load(SeqCst);
    PEAK.store(base, SeqCst);
    let value = run();
    (value, PEAK.load(SeqCst) - base)
}

#[test]
fn a_message_index_is_never_expanded_into_entries() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    // The workload's header and channel, then one message index of a million
    // 16-byte entries: a 16 MiB record. It is retained as its wire bytes;
    // parsing it into a vector of entries would hold a second 16 MiB that no
    // budget charges.
    let source = workload();
    let mut input = MCAP_MAGIC.to_vec();
    let mut pos = 8;
    while source[pos] != 5 {
        let n = u64::from_le_bytes(source[pos + 1..pos + 9].try_into().unwrap()) as usize;
        input.extend_from_slice(&source[pos..pos + 9 + n]);
        pos += 9 + n;
    }
    let entries = 1usize << 20;
    let mut body = Vec::with_capacity(6 + 16 * entries);
    body.extend_from_slice(&1u16.to_le_bytes());
    body.extend_from_slice(&((16 * entries) as u32).to_le_bytes());
    for i in 0..entries as u64 {
        body.extend_from_slice(&i.to_le_bytes());
        body.extend_from_slice(&(i * 64).to_le_bytes());
    }
    append(&mut input, 7, &body);
    append(&mut input, 0x0f, &[0; 4]);
    append(&mut input, 2, &[0; 20]);
    input.extend_from_slice(&MCAP_MAGIC);
    let limits = McapImportLimits::default()
        .with_record_bytes(body.len())
        .unwrap()
        .with_retained_bytes(1 << 30)
        .unwrap();

    let (streamed, stream_peak) = growth(|| {
        let mut index = 0;
        import_mcap(&input[..], limits, |event| {
            if let McapEventKind::Auxiliary { opcode: 7, data } = event.kind {
                assert_eq!(data, &body[..]);
                index += 1;
            }
            Ok(())
        })
        .map(|_| index)
    });
    assert_eq!(streamed.unwrap(), 1);
    let (archive, archive_peak) = growth(|| McapArchive::from_reader(&input[..], limits));
    let archive = archive.unwrap();
    let kept = archive.auxiliary().iter().find(|r| r.opcode == 7).unwrap();
    assert_eq!(kept.data, body);
    eprintln!(
        "message index of {} bytes: stream peak {stream_peak}, archive peak {archive_peak}",
        body.len()
    );
    // Streaming holds the record once, in the reader's buffer; the archive
    // adds its one retained copy. Neither holds an expanded entry vector.
    let slack = 1 << 20;
    assert!(
        stream_peak <= body.len() + slack,
        "stream peak {stream_peak}"
    );
    assert!(
        archive_peak <= 2 * body.len() + slack,
        "archive peak {archive_peak}"
    );
}

#[test]
fn a_schema_is_copied_once_and_only_when_it_fits() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    // A 4 MiB schema, repeated four times as a writer may. The first is kept;
    // a repetition is compared in place and never copied.
    let data = vec![0xa5; 4 << 20];
    let mut body = Vec::new();
    body.extend_from_slice(&1u16.to_le_bytes());
    for text in [&b"big"[..], b"opaque"] {
        body.extend_from_slice(&(text.len() as u32).to_le_bytes());
        body.extend_from_slice(text);
    }
    body.extend_from_slice(&(data.len() as u32).to_le_bytes());
    body.extend_from_slice(&data);
    let source = workload();
    let header = 9 + u64::from_le_bytes(source[9..17].try_into().unwrap()) as usize;
    let mut input = source[..8 + header].to_vec();
    for _ in 0..4 {
        append(&mut input, 3, &body);
    }
    append(&mut input, 0x0f, &[0; 4]);
    append(&mut input, 2, &[0; 20]);
    input.extend_from_slice(&MCAP_MAGIC);
    let limits = McapImportLimits::default()
        .with_record_bytes(body.len())
        .unwrap()
        .with_state_bytes(64 << 20)
        .unwrap();
    let stream = || {
        let mut schemas = 0;
        import_mcap(&input[..], limits, |event| {
            if let McapEventKind::Schema(schema) = event.kind {
                assert_eq!(schema.data, data);
                schemas += 1;
            }
            Ok(())
        })
        .map(|summary| (schemas, summary.schemas().len()))
    };
    let (counts, peak) = growth(stream);
    assert_eq!(counts.unwrap(), (1, 1));
    eprintln!("schema of {} bytes x4: stream peak {peak}", data.len());
    // The reader's buffer and the one kept copy.
    assert!(peak <= 2 * body.len() + (1 << 20), "stream peak {peak}");

    // Room for the reader's buffer but not the copy: an explicit refusal.
    let before = REFUSED.load(SeqCst);
    CEILING.store(LIVE.load(SeqCst) + body.len() + (1 << 20), SeqCst);
    let refused = stream();
    CEILING.store(usize::MAX, SeqCst);
    assert!(out_of_memory(refused), "the schema copy must be refused");
    assert!(REFUSED.load(SeqCst) > before);
}

/// Run one late-allocation case in a child process of this binary. Before the
/// importer admitted these allocations each case aborted the process, and a
/// regression must fail its own test rather than end every test here.
fn in_child(case: &str) {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["late_child", "--exact", "--nocapture", "--test-threads=1"])
        .env("NEURADIX_LATE_CASE", case)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{case} ended with {}:\n{stderr}",
        output.status
    );
    assert!(
        stderr.contains(&format!("late case {case} checked")),
        "{case} did not run:\n{stderr}"
    );
    for line in stderr.lines().filter(|l| l.contains("no abort")) {
        eprintln!("{line}");
    }
}

fn string(out: &mut Vec<u8>, text: &[u8]) {
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text);
}
fn message(out: &mut Vec<u8>, sequence: u32, len: usize) {
    let mut body = Vec::with_capacity(22 + len);
    body.extend_from_slice(&1u16.to_le_bytes());
    body.extend_from_slice(&sequence.to_le_bytes());
    body.extend_from_slice(&u64::from(sequence).to_le_bytes());
    body.extend_from_slice(&u64::from(sequence).to_le_bytes());
    body.resize(22 + len, sequence as u8);
    append(out, 5, &body);
}
/// Magic, header and one channel, then `messages` of the given lengths.
fn opening(messages: &[usize]) -> Vec<u8> {
    let mut out = MCAP_MAGIC.to_vec();
    let mut header = Vec::new();
    string(&mut header, b"late");
    string(&mut header, b"exchange_memory");
    append(&mut out, 1, &header);
    let mut channel = Vec::new();
    channel.extend_from_slice(&1u16.to_le_bytes());
    channel.extend_from_slice(&0u16.to_le_bytes());
    string(&mut channel, b"load");
    string(&mut channel, b"opaque");
    channel.extend_from_slice(&0u32.to_le_bytes());
    append(&mut out, 4, &channel);
    for (sequence, len) in messages.iter().enumerate() {
        message(&mut out, sequence as u32, *len);
    }
    out
}
/// DataEnd and Footer without CRCs, summary or indexes.
fn closing(mut out: Vec<u8>) -> Vec<u8> {
    append(&mut out, 0x0f, &[0; 4]);
    append(&mut out, 2, &[0; 20]);
    out.extend_from_slice(&MCAP_MAGIC);
    out
}
/// Sixteen 4 KiB messages, then one of 512 KiB: larger than any before it.
fn late_message() -> Vec<u8> {
    let mut lengths = vec![4 << 10; 16];
    lengths.push(512 << 10);
    closing(opening(&lengths))
}
/// A 512 KiB message, so the reader already holds more than what follows;
/// sixteen 4 KiB messages; then `late`, appended by the caller.
fn after_a_large_message(late: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut lengths = vec![512 << 10];
    lengths.extend([4 << 10; 16]);
    let mut out = opening(&lengths);
    late(&mut out);
    closing(out)
}
/// Metadata of 1,000 entries with 200-byte values, about 210 KiB.
fn late_metadata(out: &mut Vec<u8>) {
    let mut map = Vec::new();
    for i in 0..1000 {
        string(&mut map, format!("k{i:04}").as_bytes());
        string(&mut map, &[b'v'; 200]);
    }
    let mut body = Vec::new();
    string(&mut body, b"late");
    body.extend_from_slice(&(map.len() as u32).to_le_bytes());
    body.extend_from_slice(&map);
    append(out, 0x0c, &body);
}
/// One LZ4 chunk of three 4 KiB messages, sequences 17 to 19.
fn late_lz4_chunk(out: &mut Vec<u8>) {
    let mut plain = Vec::new();
    for sequence in 17..20 {
        message(&mut plain, sequence, 4 << 10);
    }
    let mut encoder = lz4::EncoderBuilder::new().build(Vec::new()).unwrap();
    encoder.write_all(&plain).unwrap();
    let (stored, result) = encoder.finish();
    result.unwrap();
    let mut body = Vec::new();
    body.extend_from_slice(&17u64.to_le_bytes());
    body.extend_from_slice(&19u64.to_le_bytes());
    body.extend_from_slice(&(plain.len() as u64).to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    string(&mut body, b"lz4");
    body.extend_from_slice(&(stored.len() as u64).to_le_bytes());
    body.extend_from_slice(&stored);
    append(out, 6, &body);
}

/// A new schema of 256 KiB, larger than the probe's slack.
fn late_schema(out: &mut Vec<u8>) {
    let mut body = Vec::new();
    body.extend_from_slice(&1u16.to_le_bytes());
    string(&mut body, b"s");
    string(&mut body, b"e");
    string(&mut body, &[0x5a; LATE_SCHEMA]);
    append(out, 3, &body);
}
const LATE_SCHEMA: usize = 256 << 10;
/// A channel with no messages, then a summary of statistics and their summary
/// offset. Statistics with no channel counts parse without allocating, so
/// nothing is freed between them and the offset.
fn summarised() -> Vec<u8> {
    let mut out = opening(&[]);
    append(&mut out, 0x0f, &[0; 4]);
    let summary_start = out.len() as u64;
    let mut stats = Vec::new();
    stats.extend_from_slice(&0u64.to_le_bytes()); // messages
    stats.extend_from_slice(&0u16.to_le_bytes()); // schemas
    stats.extend_from_slice(&1u32.to_le_bytes()); // channels
    stats.extend_from_slice(&[0; 12]); // attachments, metadata, chunks
    stats.extend_from_slice(&[0; 16]); // message start and end times
    stats.extend_from_slice(&0u32.to_le_bytes()); // no channel counts
    append(&mut out, 0x0b, &stats);
    let offset_start = out.len() as u64;
    let mut offset = vec![0x0b];
    offset.extend_from_slice(&summary_start.to_le_bytes());
    offset.extend_from_slice(&(offset_start - summary_start).to_le_bytes());
    append(&mut out, 0x0e, &offset);
    let mut footer = Vec::new();
    footer.extend_from_slice(&summary_start.to_le_bytes());
    footer.extend_from_slice(&offset_start.to_le_bytes());
    footer.extend_from_slice(&0u32.to_le_bytes());
    append(&mut out, 2, &footer);
    out.extend_from_slice(&MCAP_MAGIC);
    out
}
/// A Neuradix-profile file whose manifest carries an unknown field of nested
/// single-entry objects: their value tree takes about 128 bytes per input
/// byte, more than the manifest parse admits.
fn unknown_manifest_field() -> Vec<u8> {
    let nested = format!("{}0{}", "{\"\":".repeat(124), "}".repeat(124));
    let mut json =
        String::from(r#"{"formatVersion":1,"writer":"","channels":[],"software":[],"x":["#);
    while json.len() + nested.len() + 3 <= 65_000 {
        json.push_str(&nested);
        json.push(',');
    }
    json.pop();
    json.push_str("]}");
    let mut out = MCAP_MAGIC.to_vec();
    let mut header = Vec::new();
    string(&mut header, b"neuradix");
    string(
        &mut header,
        concat!("neuradix-record/", env!("CARGO_PKG_VERSION")).as_bytes(),
    );
    append(&mut out, 1, &header);
    let mut map = Vec::new();
    string(&mut map, b"json");
    string(&mut map, json.as_bytes());
    let mut body = Vec::new();
    string(&mut body, b"neuradix.manifest");
    body.extend_from_slice(&(map.len() as u32).to_le_bytes());
    body.extend_from_slice(&map);
    append(&mut out, 0x0c, &body);
    closing(out)
}

/// Stream `input`, leaving `room` bytes of budget once message `last` has been
/// visited, so that whatever follows arrives when memory is spent. Returns the
/// result, the messages and the metadata seen.
fn stream_spent(
    input: &[u8],
    last: u32,
    room: usize,
) -> (neuradix_record::Result<u64>, u32, usize) {
    let mut seen = 0u32;
    let mut metadata = 0;
    let result = import_mcap(input, McapImportLimits::default(), |event| {
        match event.kind {
            McapEventKind::Message(m) => {
                assert_eq!(m.sequence, seen, "no message is skipped");
                seen += 1;
                if m.sequence == last {
                    CEILING.store(LIVE.load(SeqCst) + room, SeqCst);
                }
            }
            McapEventKind::Metadata(m) => metadata += m.entries.len(),
            _ => {}
        }
        Ok(())
    });
    CEILING.store(usize::MAX, SeqCst);
    (
        result.map(|summary| summary.stats().messages),
        seen,
        metadata,
    )
}

/// Rooms from none to `top` in steps of `step`, then the named rooms, then
/// ample room. Every case runs at each: a refusal or the full success.
fn rooms(top: usize, step: usize, named: &[usize]) -> Vec<usize> {
    let mut rooms: Vec<usize> = (0..=top).step_by(step).collect();
    rooms.extend_from_slice(named);
    rooms.push(AMPLE);
    rooms
}
const AMPLE: usize = 8 << 20;

/// Tally a case's outcomes, check it both refused and succeeded, and report.
#[derive(Default)]
struct Tally {
    refused: Vec<usize>,
    fit: Vec<usize>,
}
impl Tally {
    fn note(&mut self, room: usize, fits: bool) {
        if fits {
            &mut self.fit
        } else {
            &mut self.refused
        }
        .push(room);
    }
    fn report(self, case: &str) {
        assert!(!self.refused.is_empty(), "{case}: never refused");
        assert_eq!(self.fit.last(), Some(&AMPLE), "{case}: ample room failed");
        let most = self.refused.iter().max().unwrap();
        let least = self.fit.iter().min().unwrap();
        eprintln!(
            "{case}: {} rooms refused (largest {most}), {} fit (smallest {least}), no abort",
            self.refused.len(),
            self.fit.len()
        );
    }
}

fn late_case(case: &str) {
    let mut tally = Tally::default();
    match case {
        // The reader must grow by about 512 KiB for the last record.
        "stream_message" => {
            let input = late_message();
            for room in rooms(2 << 20, 4 << 10, &[64 << 10]) {
                let (result, seen, _) = stream_spent(&input, 15, room);
                match result {
                    Ok(messages) => assert_eq!((messages, seen), (17, 17), "{room}"),
                    Err(error) => {
                        assert!(out_of_memory::<()>(Err(error)), "{room}");
                        assert_eq!(seen, 16, "every message before it was delivered");
                    }
                }
                tally.note(room, seen == 17);
            }
            assert!(tally.refused.contains(&(64 << 10)));
        }
        // The archive's budget fits the small messages, not the late growth.
        "archive_message" => {
            let input = late_message();
            let limits = McapImportLimits::default();
            for room in rooms(2 << 20, 4 << 10, &[512 << 10]) {
                CEILING.store(LIVE.load(SeqCst) + room, SeqCst);
                let archive = McapArchive::from_reader(&input[..], limits);
                CEILING.store(usize::MAX, SeqCst);
                let fits = archive.is_ok();
                match archive {
                    Ok(archive) => assert_eq!(archive.messages().len(), 17, "{room}"),
                    refused => assert!(out_of_memory(refused), "{room}"),
                }
                tally.note(room, fits);
            }
            assert!(tally.refused.contains(&(512 << 10)));
        }
        // The reader already holds the record; its parsed map does not fit.
        "stream_metadata" => {
            let input = after_a_large_message(late_metadata);
            for room in rooms(2 << 20, 4 << 10, &[]) {
                let (result, seen, metadata) = stream_spent(&input, 16, room);
                let fits = result.is_ok();
                match result {
                    Ok(messages) => assert_eq!((messages, seen, metadata), (17, 17, 1000)),
                    refused => {
                        assert!(out_of_memory(refused), "{room}");
                        assert_eq!((seen, metadata), (17, 0), "{room}");
                    }
                }
                tally.note(room, fits);
            }
        }
        // The chunk is small, but the LZ4 decoder's 32 KiB buffer does not fit.
        "stream_lz4_chunk" => {
            let input = after_a_large_message(late_lz4_chunk);
            for room in rooms(512 << 10, 1 << 10, &[]) {
                let (result, seen, _) = stream_spent(&input, 16, room);
                let fits = result.is_ok();
                match result {
                    Ok(messages) => assert_eq!((messages, seen), (20, 20), "{room}"),
                    refused => {
                        assert!(out_of_memory(refused), "{room}");
                        assert_eq!(seen, 17, "{room}");
                    }
                }
                tally.note(room, fits);
            }
            assert!(tally.refused.contains(&(16 << 10)));
        }
        // A new schema whose copy spends the slack admitted with the parse:
        // its table entry must still be admitted. The window is one map node
        // wide, so it is named as well as swept.
        "stream_schema" => {
            let input = after_a_large_message(late_schema);
            let named: Vec<usize> = (0..=4096).step_by(64).map(|n| LATE_SCHEMA + n).collect();
            for room in rooms(LATE_SCHEMA + (512 << 10), 4 << 10, &named) {
                let (result, seen, _) = stream_spent(&input, 16, room);
                let fits = result.is_ok();
                match result {
                    Ok(messages) => assert_eq!((messages, seen), (17, 17), "{room}"),
                    refused => {
                        assert!(out_of_memory(refused), "{room}");
                        assert_eq!(seen, 17, "{room}");
                    }
                }
                tally.note(room, fits);
            }
            assert!(tally.refused.contains(&(LATE_SCHEMA + 512)));
        }
        // A summary offset, which the vendor parses without allocating, once
        // the statistics before it have spent the budget: the importer's own
        // table of summary groups must still be admitted.
        "stream_summary_offset" => {
            let input = summarised();
            for room in rooms(256 << 10, 1 << 10, &[16]) {
                let result = import_mcap(&input[..], McapImportLimits::default(), |event| {
                    if let McapEventKind::Auxiliary { opcode: 0x0b, .. } = event.kind {
                        CEILING.store(LIVE.load(SeqCst) + room, SeqCst);
                    }
                    Ok(())
                });
                CEILING.store(usize::MAX, SeqCst);
                let fits = result.is_ok();
                match result {
                    Ok(summary) => assert_eq!(summary.stats().records, 6, "{room}"),
                    refused => assert!(out_of_memory(refused), "{room}"),
                }
                tally.note(room, fits);
            }
            assert!(tally.refused.contains(&16));
        }
        // The projection's manifest parse, once the archive is held: a
        // manifest of 64 channels, and one of software entries with empty
        // names, the densest value tree the manifest's own fields allow.
        "projection_manifest" => {
            let mut builder = RecordingManifest::builder("exchange_memory");
            for id in 1..=64 {
                builder = builder.channel(Channel {
                    id,
                    name: format!("channel/{id:03}/with/a/long/name"),
                    schema_id: format!("schema.{id:03}.opaque"),
                    clock_domain: "monotonic".into(),
                    wire: None,
                });
            }
            let manifest = builder.build();
            let mut writer = McapWriter::new(Vec::new(), &manifest).unwrap();
            for i in 0..64u64 {
                let at = Timestamp::new(ClockDomain::Monotonic, i128::from(i));
                writer
                    .write_record(1 + i as u16, i, at, &[i as u8])
                    .unwrap();
            }
            let channels = writer.finish().unwrap();
            let mut builder = RecordingManifest::builder("");
            for _ in 0..2500 {
                builder = builder.software(SoftwareId::new("", ""));
            }
            let software = McapWriter::new(Vec::new(), &builder.build())
                .unwrap()
                .finish()
                .unwrap();
            let limits = McapImportLimits::default();
            for (input, records, top, step) in [
                (&channels, 64, 2 << 20, 8 << 10),
                (&software, 0, 8 << 20, 64 << 10),
            ] {
                for room in rooms(top, step, &[]) {
                    let archive = McapArchive::from_reader(&input[..], limits).unwrap();
                    CEILING.store(LIVE.load(SeqCst) + room, SeqCst);
                    let projected = archive.try_into_recording();
                    CEILING.store(usize::MAX, SeqCst);
                    let fits = projected.is_ok();
                    match projected {
                        Ok(recording) => assert_eq!(recording.records().len(), records),
                        refused => assert!(out_of_memory(refused), "{room}"),
                    }
                    tally.note(room, fits);
                }
            }
        }
        // An unknown manifest field is refused before its value tree, which
        // would not fit, is built; with less room, the parse is refused first.
        "projection_unknown_field" => {
            let input = unknown_manifest_field();
            let limits = McapImportLimits::default();
            for room in rooms(12 << 20, 256 << 10, &[7 << 20]) {
                let archive = McapArchive::from_reader(&input[..], limits).unwrap();
                CEILING.store(LIVE.load(SeqCst) + room, SeqCst);
                let projected = archive.try_into_recording();
                CEILING.store(usize::MAX, SeqCst);
                let unknown = matches!(projected, Err(RecordError::UnsupportedMcap(_)));
                assert!(unknown || out_of_memory(projected), "{room}");
                tally.note(room, unknown);
            }
            assert!(tally.fit.contains(&(7 << 20)));
        }
        other => panic!("unknown late case {other}"),
    }
    tally.report(case);
}

#[test]
fn late_child() {
    let Ok(case) = std::env::var("NEURADIX_LATE_CASE") else {
        return;
    };
    late_case(&case);
    eprintln!("late case {case} checked");
}

#[test]
fn a_late_larger_record_is_refused_while_streaming_not_aborted() {
    in_child("stream_message");
}
#[test]
fn a_late_larger_record_is_refused_by_the_archive_not_aborted() {
    in_child("archive_message");
}
#[test]
fn a_late_metadata_map_that_does_not_fit_is_refused_not_aborted() {
    in_child("stream_metadata");
}
#[test]
fn a_late_lz4_decoder_that_does_not_fit_is_refused_not_aborted() {
    in_child("stream_lz4_chunk");
}
#[test]
fn a_manifest_parse_that_does_not_fit_is_refused_not_aborted() {
    in_child("projection_manifest");
}
#[test]
fn a_late_schema_entry_that_does_not_fit_is_refused_not_aborted() {
    in_child("stream_schema");
}
#[test]
fn a_late_summary_offset_that_does_not_fit_is_refused_not_aborted() {
    in_child("stream_summary_offset");
}
#[test]
fn an_unknown_manifest_field_is_refused_before_its_tree_is_built() {
    in_child("projection_unknown_field");
}

#[test]
fn a_declared_length_costs_at_most_the_record_cap() {
    let _turn = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    // The magic and a header record's opcode and length, and nothing more.
    // The reader grows to the declared length at once, so a length up to the
    // record cap is reserved before its bytes arrive; one beyond it is refused
    // first. Either way the import fails on the input, not on memory.
    let cap = McapImportLimits::default().record_bytes();
    for (declared, most) in [(cap, cap + (1 << 20)), (cap + 1, 256 << 10)] {
        let mut input = MCAP_MAGIC.to_vec();
        input.push(1);
        input.extend_from_slice(&(declared as u64).to_le_bytes());
        let (result, peak) =
            growth(|| import_mcap(&input[..], McapImportLimits::default(), |_| Ok(())));
        let error = result.unwrap_err();
        eprintln!("17 bytes declaring {declared}: peak {peak}, {error}");
        assert!(
            !matches!(&error, RecordError::Io(e) if e.kind() == std::io::ErrorKind::OutOfMemory),
            "{error}"
        );
        assert!(peak <= most, "17 bytes declaring {declared}: peak {peak}");
    }
}
