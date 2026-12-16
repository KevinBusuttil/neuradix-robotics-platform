//! Bounded native reads (`NativeRecording::from_reader` and
//! `NativeRecording::from_file`): limits apply while reading, never after an
//! unbounded allocation.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::PathBuf;

use neuradix_record::*;
use neuradix_time::{ClockDomain, Timestamp};

// A per-thread allocation probe: while `WATCHING` is set on a thread, it
// records the largest single request that thread makes and refuses requests
// above `REFUSE_ABOVE`. Other threads (the test harness) are unaffected.
thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
    static REFUSE_ABOVE: Cell<usize> = const { Cell::new(usize::MAX) };
}
struct Probe;
unsafe impl GlobalAlloc for Probe {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let refuse = WATCHING
            .try_with(|on| {
                if !on.get() {
                    return false;
                }
                LARGEST.with(|l| l.set(l.get().max(layout.size())));
                layout.size() > REFUSE_ABOVE.with(Cell::get)
            })
            .unwrap_or(false);
        if refuse {
            return std::ptr::null_mut();
        }
        // SAFETY: forwarded unchanged to the system allocator.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr/layout come from the matching System allocation above.
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static PROBE: Probe = Probe;

/// Run `f` with the probe on, refusing requests above `refuse_above`; returns
/// its result and the largest single request it made.
fn watched<T>(refuse_above: usize, f: impl FnOnce() -> T) -> (T, usize) {
    LARGEST.with(|l| l.set(0));
    REFUSE_ABOVE.with(|r| r.set(refuse_above));
    WATCHING.with(|w| w.set(true));
    let out = f();
    WATCHING.with(|w| w.set(false));
    REFUSE_ABOVE.with(|r| r.set(usize::MAX));
    (out, LARGEST.with(Cell::get))
}

/// A fresh scratch file path under Cargo's per-target test directory.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bounded-native");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

/// Open `path`, read up to `probe_len` leading bytes as a caller's format
/// probe, and decode the rest with `from_file`.
fn via_file(path: &PathBuf, probe_len: usize, limits: NativeReadLimits) -> Result<NativeRecording> {
    let mut file = File::open(path).unwrap();
    let mut probe = vec![0u8; probe_len];
    let mut got = 0;
    while got < probe_len {
        match file.read(&mut probe[got..]).unwrap() {
            0 => break,
            n => got += n,
        }
    }
    probe.truncate(got);
    NativeRecording::from_file(file, &probe, limits)
}

/// A comparable rendering of a decode result.
fn outcome(r: &Result<NativeRecording>) -> String {
    match r {
        Ok(rec) => format!("ok {:?} {:?}", rec.manifest(), rec.records()),
        Err(e) => format!("err {e}"),
    }
}

fn recording(records: u64, payload: usize) -> Vec<u8> {
    let manifest = RecordingManifest::builder("bounded-native").build();
    let mut w = NativeRecordWriter::new(Vec::new(), &manifest).unwrap();
    for i in 0..records {
        let at = Timestamp::new(ClockDomain::Simulation, -(i as i128));
        w.write_record(0, i, at, &vec![i as u8; payload]).unwrap();
    }
    w.finish().unwrap()
}

/// A reader that returns at most `step` bytes and an `Interrupted` error
/// before every read, counting the bytes it hands out.
struct Stingy<'a> {
    data: &'a [u8],
    step: usize,
    interrupt: bool,
    served: usize,
}
impl Read for Stingy<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.interrupt = !self.interrupt;
        if self.interrupt {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let n = buf.len().min(self.step).min(self.data.len());
        buf[..n].copy_from_slice(&self.data[..n]);
        self.data = &self.data[n..];
        self.served += n;
        Ok(n)
    }
}

#[test]
fn exact_limits_accept_and_one_less_rejects() {
    let bytes = recording(5, 10);
    let len = bytes.len() as u64;
    let ok =
        NativeRecording::from_reader(&bytes[..], NativeReadLimits::new(len, 5).unwrap()).unwrap();
    assert_eq!(
        ok.records(),
        NativeRecording::from_bytes(&bytes).unwrap().records()
    );
    let err = NativeRecording::from_reader(&bytes[..], NativeReadLimits::new(len - 1, 5).unwrap())
        .unwrap_err();
    assert!(
        matches!(err, RecordError::ReadLimit { kind: "input bytes", limit } if limit == len - 1)
    );
    let err = NativeRecording::from_reader(&bytes[..], NativeReadLimits::new(len, 4).unwrap())
        .unwrap_err();
    assert!(matches!(
        err,
        RecordError::ReadLimit {
            kind: "records",
            limit: 4
        }
    ));
}

#[test]
fn reading_stops_one_byte_past_the_limit() {
    // A 1 MiB stream against a 1 KiB cap: at most cap + 1 bytes are consumed.
    let bytes = recording(1, 1 << 20);
    let mut reader = Stingy {
        data: &bytes,
        step: 777,
        interrupt: false,
        served: 0,
    };
    let err = NativeRecording::from_reader(&mut reader, NativeReadLimits::new(1024, 10).unwrap())
        .unwrap_err();
    assert!(matches!(
        err,
        RecordError::ReadLimit {
            kind: "input bytes",
            ..
        }
    ));
    assert_eq!(reader.served, 1025);
}

#[test]
fn chunked_and_interrupted_reads_decode_identically() {
    let bytes = recording(300, 3);
    let reader = Stingy {
        data: &bytes,
        step: 5,
        interrupt: false,
        served: 0,
    };
    let got = NativeRecording::from_reader(reader, NativeReadLimits::default()).unwrap();
    let want = NativeRecording::from_bytes(&bytes).unwrap();
    assert_eq!(got.manifest(), want.manifest());
    assert_eq!(got.records(), want.records());
    // Signed timestamps survive.
    assert_eq!(
        got.records()[299].timestamp,
        Timestamp::new(ClockDomain::Simulation, -299)
    );
}

#[test]
fn invalid_limits_and_defaults() {
    assert!(matches!(
        NativeReadLimits::new(0, 1),
        Err(RecordError::InvalidReadLimit("max_bytes"))
    ));
    // The sentinel `max_bytes + 1` must be representable (review finding).
    for max in [u64::MAX, usize::MAX as u64] {
        assert!(matches!(
            NativeReadLimits::new(max, 1),
            Err(RecordError::InvalidReadLimit("max_bytes"))
        ));
    }
    let largest = NativeReadLimits::new(usize::MAX as u64 - 1, 1).unwrap();
    let empty = NativeRecording::from_reader(&b""[..], largest);
    assert!(matches!(empty, Err(RecordError::Truncated(0))));
    assert!(matches!(
        NativeRecording::from_reader(&b""[..], NativeReadLimits::new(1, 1).unwrap()),
        Err(RecordError::Truncated(0))
    ));
    assert!(matches!(
        NativeReadLimits::new(1, 0),
        Err(RecordError::InvalidReadLimit("max_records"))
    ));
    let d = NativeReadLimits::default();
    assert_eq!(d.max_bytes(), 256 << 20);
    assert_eq!(d.max_records(), 1 << 20);
    // Truncated or foreign input still fails decoding, not the limits.
    let bytes = recording(2, 4);
    assert!(matches!(
        NativeRecording::from_reader(&bytes[..bytes.len() - 1], d),
        Err(RecordError::Truncated(_))
    ));
    assert!(matches!(
        NativeRecording::from_reader(&b"NOTREC\x01"[..], d),
        Err(RecordError::BadMagic)
    ));
}

#[test]
fn oversized_regular_file_is_refused_from_its_size_before_reading() {
    // A sparse file one byte past the default cap: refused from its metadata,
    // with the streaming bound's error, nothing further read and no large
    // allocation made.
    let path = scratch("sparse-over");
    let file = File::create(&path).unwrap();
    file.set_len(NativeReadLimits::DEFAULT_MAX_BYTES + 1)
        .unwrap();
    drop(file);
    let mut file = File::open(&path).unwrap();
    let mut probe = [0u8; 8];
    file.read_exact(&mut probe).unwrap();
    let mut position = file.try_clone().unwrap(); // shares the file offset
    let (result, largest) = watched(usize::MAX, || {
        NativeRecording::from_file(file, &probe, NativeReadLimits::default())
    });
    let err = result.unwrap_err();
    assert!(
        matches!(err, RecordError::ReadLimit { kind: "input bytes", limit } if limit == 256 << 20),
        "{err}"
    );
    assert_eq!(
        err.to_string(),
        "native recording input bytes limit exceeded (268435456)"
    );
    assert_eq!(
        position.stream_position().unwrap(),
        8,
        "read past the probe"
    );
    assert!(largest < 64 << 10, "largest allocation {largest} bytes");

    // A small explicit cap behaves the same at its own boundary: the exact
    // length decodes and one byte more is refused before reading.
    let bytes = recording(4, 9);
    let len = bytes.len() as u64;
    std::fs::write(&path, &bytes).unwrap();
    let exact = NativeReadLimits::new(len, 4).unwrap();
    assert_eq!(
        outcome(&via_file(&path, 8, exact)),
        outcome(&NativeRecording::from_bytes(&bytes))
    );
    let under = NativeReadLimits::new(len - 1, 4).unwrap();
    let mut file = File::open(&path).unwrap();
    let mut position = file.try_clone().unwrap();
    let mut probe = [0u8; 8];
    file.read_exact(&mut probe).unwrap();
    let err = NativeRecording::from_file(file, &probe, under).unwrap_err();
    assert!(
        matches!(err, RecordError::ReadLimit { kind: "input bytes", limit } if limit == len - 1)
    );
    assert_eq!(position.stream_position().unwrap(), 8);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn a_buffer_that_cannot_grow_is_an_out_of_memory_error_not_a_limit() {
    // Requests above 1 MiB fail; the input is well under the byte cap, so a
    // limit error here would misreport an allocation failure as a bad file.
    let header = recording(0, 0);
    let input = header.chain(std::io::repeat(0).take(4 << 20));
    let (result, largest) = watched(1 << 20, || {
        NativeRecording::from_reader(input, NativeReadLimits::default())
    });
    let err = result.unwrap_err();
    assert!(
        matches!(&err, RecordError::Io(e) if e.kind() == std::io::ErrorKind::OutOfMemory),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "recording i/o error: out of memory");
    assert!(largest > 1 << 20, "the refused request was {largest} bytes");
}

#[test]
fn manifest_cap_accepts_exact_rejects_one_over_and_keeps_truncation() {
    let bytes = recording(2, 3);
    let manifest_len = u32::from_le_bytes(bytes[7..11].try_into().unwrap());
    let limits = |cap| {
        NativeReadLimits::default()
            .with_max_manifest_bytes(cap)
            .unwrap()
    };

    let exact = NativeRecording::from_reader(&bytes[..], limits(manifest_len)).unwrap();
    assert_eq!(
        exact.records(),
        NativeRecording::from_bytes(&bytes).unwrap().records()
    );
    let err = NativeRecording::from_reader(&bytes[..], limits(manifest_len - 1)).unwrap_err();
    assert!(
        matches!(err, RecordError::ReadLimit { kind: "manifest bytes", limit } if limit == u64::from(manifest_len) - 1),
        "{err}"
    );
    assert_eq!(
        err.to_string(),
        format!(
            "native recording manifest bytes limit exceeded ({})",
            manifest_len - 1
        )
    );

    // A manifest cut short is a truncation whatever the cap, and a length
    // field of u32::MAX over a short input is a truncation too.
    let cut = &bytes[..11 + manifest_len as usize - 1];
    assert!(matches!(
        NativeRecording::from_reader(cut, limits(1)),
        Err(RecordError::Truncated(11))
    ));
    let mut huge = bytes[..7].to_vec();
    huge.extend_from_slice(&u32::MAX.to_le_bytes());
    huge.extend_from_slice(b"{}");
    assert!(matches!(
        NativeRecording::from_reader(&huge[..], NativeReadLimits::default()),
        Err(RecordError::Truncated(11))
    ));

    // `from_bytes` keeps no manifest cap; the default and validation hold.
    assert!(NativeRecording::from_bytes(&bytes).is_ok());
    assert_eq!(
        NativeReadLimits::default().max_manifest_bytes(),
        NativeReadLimits::DEFAULT_MAX_MANIFEST_BYTES
    );
    assert_eq!(NativeReadLimits::DEFAULT_MAX_MANIFEST_BYTES, 16 << 20);
    assert_eq!(
        NativeReadLimits::new(1024, 1).unwrap().max_manifest_bytes(),
        16 << 20
    );
    assert!(matches!(
        NativeReadLimits::default().with_max_manifest_bytes(0),
        Err(RecordError::InvalidReadLimit("max_manifest_bytes"))
    ));
    let kept = NativeReadLimits::new(1024, 7)
        .unwrap()
        .with_max_manifest_bytes(5)
        .unwrap();
    assert_eq!((kept.max_bytes(), kept.max_records()), (1024, 7));
}

#[test]
fn record_cap_is_checked_before_a_partial_trailing_record() {
    // N complete records then a partial one: at a cap of N the cap is reached
    // first; above it the partial record is a truncation.
    let mut bytes = recording(3, 2);
    bytes.extend_from_slice(&[0, 0, 9]);
    let at =
        |n| NativeRecording::from_reader(&bytes[..], NativeReadLimits::new(1 << 20, n).unwrap());
    assert!(matches!(
        at(3),
        Err(RecordError::ReadLimit {
            kind: "records",
            limit: 3
        })
    ));
    assert!(matches!(at(4), Err(RecordError::Truncated(_))));
}

#[test]
fn from_file_agrees_with_from_bytes_on_every_prefix() {
    let bytes = recording(3, 5);
    let path = scratch("prefixes");
    for end in 0..=bytes.len() {
        std::fs::write(&path, &bytes[..end]).unwrap();
        let want = outcome(&NativeRecording::from_bytes(&bytes[..end]));
        for probe in [0, 6, 8] {
            let got = outcome(&via_file(&path, probe, NativeReadLimits::default()));
            assert_eq!(got, want, "prefix {end}, probe {probe}");
        }
    }
    // Valid input keeps its replay digest.
    std::fs::write(&path, &bytes).unwrap();
    let got = via_file(&path, 8, NativeReadLimits::default()).unwrap();
    assert_eq!(
        replay_digest(&got),
        replay_digest(&NativeRecording::from_bytes(&bytes).unwrap())
    );
    std::fs::remove_file(&path).unwrap();
}

#[cfg(unix)]
#[test]
fn a_pipe_is_bounded_while_it_is_read() {
    use std::os::fd::OwnedFd;

    let bytes = recording(40, 7);
    let len = bytes.len() as u64;
    let feed = |limits: NativeReadLimits| {
        let (reader, mut writer) = std::io::pipe().unwrap();
        let data = bytes.clone();
        let feeder = std::thread::spawn(move || {
            // Short writes; a refused reader closes the pipe early.
            for piece in data.chunks(3) {
                if writer.write_all(piece).is_err() {
                    break;
                }
            }
        });
        let file = File::from(OwnedFd::from(reader));
        let result = NativeRecording::from_file(file, &[], limits);
        feeder.join().unwrap();
        result
    };
    let exact = feed(NativeReadLimits::new(len, 40).unwrap()).unwrap();
    assert_eq!(
        exact.records(),
        NativeRecording::from_bytes(&bytes).unwrap().records()
    );
    assert!(matches!(
        feed(NativeReadLimits::new(len - 1, 40).unwrap()),
        Err(RecordError::ReadLimit { kind: "input bytes", limit }) if limit == len - 1
    ));
    assert!(matches!(
        feed(NativeReadLimits::new(len, 39).unwrap()),
        Err(RecordError::ReadLimit {
            kind: "records",
            limit: 39
        })
    ));
}
