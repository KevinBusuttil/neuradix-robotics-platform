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
//! are never copied beyond what is kept. Other allocations are still
//! infallible (the vendor parser's read buffer and parsed records, the `lz4`
//! crate's decoder buffer, this crate's definition and metadata maps, and the
//! projection's manifest parse and channel maps): each ceiling here
//! leaves room for them, because refusing one aborts the process. They are
//! residuals in WP-A06-MCAP-Exchange-Qualification.md. Workloads are built
//! before the budget is armed, and the tests run one at a time because the
//! budget is global.
//!
//! liblz4's own allocations use the C allocator and are not seen here. Their
//! mapping to the same error is unit-tested on liblz4's error text; under the
//! address-space sweep in `fixtures/memory.py` a cap reaches it only where
//! liblz4 itself runs out, which depends on binary layout.
use neuradix_record::{
    Channel, MCAP_MAGIC, McapArchive, McapChannel, McapEventKind, McapHeader, McapImportLimits,
    McapMessageRef, McapStreamWriter, McapWriteLimits, McapWriter, RecordError, RecordingManifest,
    import_mcap,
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
