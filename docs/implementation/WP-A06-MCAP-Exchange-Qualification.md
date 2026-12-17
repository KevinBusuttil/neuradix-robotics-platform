# WP-A06 — Independent MCAP exchange qualification

**Status:** built in milestone step M02.09, in review on branch `claude/modest-clarke-leqhcd`. Not
integrated. WP-A06 and ACC-08 stay partial: the independent Runtime/test review is pending, and
customer-scale evidence is not observed (see [Customer scale](#customer-scale-pending)). The
progress record is [Delivery Status, M02.09](Delivery-Status.md#m0209--wp-a06--qualify-independent-mcap-exchange).

This note qualifies MCAP exchange between Neuradix and an independent implementation. The bounded
importer, the streaming writer and the native reader it builds on are described in
[bounded MCAP import](WP-A06-Bounded-MCAP-Import.md),
[the bounded MCAP writer](WP-A06-Bounded-MCAP-Writer.md) and
[bounded native reads](WP-A06-Bounded-Native-Read.md).

## What "independent" means here

- **Producer:** the official Python `mcap` 1.3.1 writer, with lz4 4.4.4 and zstandard 0.23.0,
  pinned in `crates/record/tests/fixtures/requirements.txt` and run on Python 3.13 in CI.
  `generate.py` writes the fixtures and, from the same values, `representative.json` and the
  workloads' `expected.json`: the expected content is the generator's, never Neuradix's.
- **Reader:** the same package's `StreamReader` with CRC validation on, plus the scripts' own
  `struct` and `zlib` checks of record framing, footer offsets and the data and summary CRCs.
- Neither shares code with Neuradix or with the Rust `mcap` 0.25.0 parser that Neuradix uses,
  except one codec: LZ4 is coded on both sides by the reference liblz4 (1.9.4 in Python `lz4`
  4.4.4, 1.10.0 in Neuradix's `lz4-sys`). The Rust tests' own chunk parse in `exchange.rs` also
  uses the same `lz4` crate as Neuradix; their expected content comes from `representative.json`.
  Every message is compared field by field, and with a SHA-256 digest over every message in file
  order: `<HIQQQ>` (channel, sequence, log time, publish time, length), then the payload.

## Representative profiles

All supported variants carry the same content: 5 schemas (`ros2msg`, `protobuf`, `jsonschema`,
`flatbuffer` and an unknown `x-vendor/unknown`), 8 channels (two sharing a schema, a schemaless
`json` channel and a declared `cbor` channel with no messages, Unicode metadata), 3 named
metadata records (one empty) and 60 messages. The messages have publish times equal to, before and
after their log times; log times out of file order; log and publish times of 0 and `u64::MAX`; a
sequence that wraps past `u32::MAX`, a repeated sequence and an empty payload; and a 1,500-byte
message larger than the 1 KiB chunk size.

| Fixture | Layout | Compression | Data CRC | Summary, Statistics, indexes | Bytes | Neuradix |
|---|---|---|---|---|---:|---|
| `representative-unchunked` | Records | None | Yes | Yes | 8,635 | Accepted |
| `representative-raw` | 7 chunks | None | Yes | Yes | 11,449 | Accepted |
| `representative-lz4` | 7 chunks | LZ4 | Yes | Yes | 8,064 | Accepted |
| `representative-lz4-default-crc` | 7 chunks | LZ4 | No (the writer's default) | Yes | 8,064 | Accepted |
| `representative-lz4-streamed` | 7 chunks | LZ4 | No | None | 4,267 | Accepted |
| `representative-zstd` | 7 chunks | Zstandard (the writer's default) | Yes | Yes | 7,644 | Refused before any message |

The official Python writer compresses with Zstandard by default and writes no data-section CRC by
default. A producer must choose `CompressionType.LZ4` or `NONE`. Neuradix enables only uncompressed
and LZ4 chunks.

## Unsupported data: kept or refused

| Data | Outcome |
|---|---|
| Unknown schema encodings and message encodings | Kept opaquely, byte for byte, in the archive and the round trip |
| Schemaless channels, channels with no messages, empty metadata | Kept |
| Message indexes, chunk indexes, Statistics, summary offsets | Kept opaquely in the archive with their ordinals; not copied by the round trip, whose writer computes its own Statistics. A message index is checked for structure by the preflight and kept as its wire bytes, never expanded into entries |
| Zstandard or any compression other than LZ4 | Refused with `UnsupportedMcap` at the first such chunk. Messages before it have been delivered provisionally; in the fixture every chunk is Zstandard, so none is |
| Attachments, attachment indexes, unknown or private opcodes, nested chunks | Refused, as in [bounded MCAP import](WP-A06-Bounded-MCAP-Import.md#parser-and-supported-profile) (`tests/import.rs`) |
| Any foreign profile in `replay run`, `explain command`, `studio timeline`, `studio series` and `record export` | Refused by the legacy projection: "legacy Recording cannot preserve this archive" |

## What detects damage

`exchange.rs` flips every byte of every supported fixture with the masks `0x01`, `0x80` and
`0xff`, truncates every fixture at every length and removes each chunk in turn.

| Damage | Data CRC present | Chunk CRCs and Statistics only | No data CRC, Statistics or indexes |
|---|---|---|---|
| Any truncation | Refused | Refused | Refused |
| A flipped byte in a chunk that changes its decoded content | Refused | Refused | Refused |
| A flipped byte in LZ4 data that leaves the decoded chunk identical | Refused | Accepted, content unchanged | Accepted, content unchanged |
| A flipped byte in the header's profile or library | Refused | Accepted, header changed | Accepted, header changed |
| A flipped byte in a metadata record outside chunks | Refused | Accepted, metadata may change | Accepted, metadata may change |
| A flipped byte in a message index | Refused | Accepted; indexes are never used to read | No indexes |
| A whole chunk removed | Refused | Refused (Statistics) | May be accepted, with exactly the surviving messages |

Accepted flips by record, for the two fixtures without a data CRC: header 17, chunk 43, message
index 3,120 and metadata 88 in `representative-lz4-default-crc`; header 17, chunk 43 and metadata
88 in `representative-lz4-streamed`. No accepted flip changes a message, schema or channel: in
these chunked fixtures every message and definition is inside a chunk and covered by its chunk
CRC. Outside chunks in the data section only the data CRC covers a record (the summary section has its own CRC, written by default), and the official writer omits the data CRC by default
(`enable_data_crcs=False`, whatever `enable_crcs` says). In a file from its default unchunked mode
a flipped payload byte is therefore accepted and the changed message delivered; this was checked
by hand during review and is not a fixture. The unchunked fixture is written with a data CRC.

**No silent message loss** therefore holds relative to what the file records. Neuradix delivers
every message the file contains, in order, or refuses the file. A changed message is refused where
a chunk CRC or the data CRC covers it. A missing message or chunk is refused where the file carries
the data CRC or Statistics. Statistics only count, so they cannot reveal a changed message. Where a
file carries neither, no reader can tell that a chunk is missing, and Neuradix reports exactly the
messages present.

## Limits by use

### Streaming (`import_mcap`)

Memory is independent of file length. It is bounded by the record cap (default 4 MiB), the
decoded-chunk cap (8 MiB), the definition state (4 MiB) and the caller's visitor. Length is bounded
only by counts: input bytes (default 64 MiB, up to 1 TiB), cumulative decoded bytes (256 MiB, up to
1 TiB), records (2,000,000, up to 20,000,000) and messages (1,000,000, up to 10,000,000). Events are
provisional until the import returns `Ok`.

### Archive (`McapArchive::from_reader`)

Memory grows with the file up to the retained-bytes cap (default 64 MiB, up to 1 GiB), which
charges each payload plus 512 bytes per object. Payload and index copies and the message and
auxiliary lists are reserved fallibly: if the host refuses memory for one of them, the import
returns `Io(OutOfMemory)` and no partial archive. The legacy projection's record list is reserved
the same way. Other allocations can still abort the process; see [Residuals](#residuals).

### UI queries (`record inspect` and Studio inspection)

The CLI loads MCAP with `McapImportLimits::default()`; no flag changes it. `record inspect` reads
the archive directly and accepts any supported profile. `studio timeline` and `studio series`
(like `replay run`, `explain command` and `record export`) need the Neuradix profile: they
materialize the whole archive first and only then refuse a foreign file, so a refusal costs up to
the retained cap. At the default cap a Neuradix-profile file holds about 78,000 command-lineage
records (about 860 accounted bytes each), and at most 131,072 messages of any size, because of the
512-byte charge per object. Query results are bounded only through that cap: `studio series`
builds its whole report in memory (about 142 MiB peak, 145,180 KiB, at 70,393 points, below).

## Round trip

The `mcap_export roundtrip` example streams any supported file through `import_mcap` into
`McapStreamWriter` and finishes the output only after the import succeeded. The independent
reader then finds, for each of the five supported fixtures: the source profile; the library
`neuradix-record/0.0.1`; every schema, channel and metadata record; every message, in file order,
with the generator's digest; Statistics with the right counts and times; and valid data and summary
CRCs. The five outputs are 7,459 bytes each, with records in each source's data-section order. The
four chunked variants give identical bytes; the unchunked one differs because its metadata follows
the messages, while the chunked writer emits it before the last chunk. Source message indexes, chunk indexes, Statistics and summary offsets are
not copied (counted in the example's `skipped_auxiliary`).

This generic round trip is library API only. The CLI's supported export is `record export`, which
converts a native recording or a Neuradix-profile MCAP into the historical Neuradix mapping.
`verify_export.py --cli` writes a native recording itself (three channels, one with a wire
identity, sequences up to `u32::MAX` and times up to `u64::MAX`), runs `record export`, and checks
the documented mapping against it: profile `neuradix`; the manifest in one `neuradix.manifest`
metadata record; one `neuradix/schema-id` schema per channel; `neuradix` channels with
`clockDomain`, `schemaIdentity` and the wire metadata; and both MCAP times equal to the record's
time. The replay digest of the native input equals that of its export. A sequence above
`u32::MAX` or a negative time is refused, and the destination and its directory are left as they
were.

The writer accepts less than the importer can retain. It charges four times each definition's body
plus 2,048 bytes and 256 per map entry against 4 MiB of state, and caps metadata names at 4,096. At
default limits, a schema over about 1 MiB, or more than about 2,000 small metadata records, is
refused with a `WriteLimit` before finishing; widen `McapWriteLimits` for such files.

## Constrained memory and failed finalisation

- **Rust allocations:** `exchange_memory.rs` replaces the global allocator with one that refuses
  allocations beyond a ceiling and records the peak. Archive payload copies, the archive's
  message list, a decoded LZ4 chunk, a new schema's data and the projection's record list each
  fail with `Io(OutOfMemory)` when refused; the archive's index copies and auxiliary list use the
  same fallible helpers but are not refused separately. Streaming the same input under the same
  ceiling sees every message. A 16 MiB
  message index peaks at the record plus 25 KB when streamed and at two copies plus 26 KB in the
  archive; a 4 MiB schema repeated four times is held once, beside the reader's buffer.
- **Whole processes under an address-space cap (`RLIMIT_AS`):** `memory.py` runs the importer
  example at a list of whole-MiB caps from its start-up floor upwards, in eight sweeps over five
  workloads (`rep-lz4-128mib` and `rep-raw-128mib` streamed and archived, `index-at-cap` streamed
  and archived, `dense-lz4` and the incompressible LZ4 workload streamed). From
  floor + 3 MiB every sampled cap ended in a complete success with the generator's digest, or in
  an explicit out-of-memory refusal. liblz4's own allocation failure is
  reported as the same `OutOfMemory`: the mapping is unit-tested on liblz4's error text, and in gdb
  the `dense-lz4` refusal at 6 MiB came through it. Whether a whole-MiB cap lands where liblz4
  itself runs out depends on binary layout, so the sweep does not test it dependably. Below
  floor + 3 MiB the harness admits Rust's "memory allocation of N bytes failed" with N at most the
  record cap plus 64 KiB; it cannot tell which allocation failed. The aborts observed there were at
  5 and 6 MiB (floor 5) for the 1 MiB raw-chunk workload, for `index-at-cap`, a file whose one
  message index fills the 2 MiB record cap, and for the incompressible LZ4 workload (streamed and,
  for the first two, archived). From floor + 3 MiB any abort fails the check.
- **The window is not a bound.** It holds for these workloads at the sampled caps. Allocations
  that cannot fail explicitly (see [Residuals](#residuals)) can abort the process at a higher cap
  in a file shaped differently. The vendor read buffer grows only when a record is larger than any
  before it. A file with a late large record therefore makes it grow after the archive has filled
  most of the cap. Found by the documentation review: an official-writer file of 600 messages of
  60,000 bytes in raw chunks of about 120 KB (two messages each; the writer's chunk size was set to
  64 KiB) followed by 30 more in one 1.8 MB chunk (37.9 MB). Run through
  `mcap_import_memory archive`, it was refused with `OutOfMemory` at 34 to 38 MiB, aborted at
  39 MiB ("memory allocation of 262348 bytes failed") and 40 MiB (2,098,784 bytes), was refused at
  41 and 42 MiB and succeeded from 43 MiB. This is recorded as a failed check and a residual. The CLI's `record inspect` is
  swept the same way from its own floor (11 MiB): `rep-lz4-8mib` never aborts, and `index-at-cap`
  aborts at 11 and 12 MiB in the vendor parser's read buffer (`RwBuf::tail_with_size` from
  `LinearReader::insert`, seen in gdb), is refused at 13 and 14 MiB and succeeds from 15 MiB.
- **CLI queries:** `mcap_memory.rs` sweeps six commands from 16 to 256 MiB. Each succeeds with
  exactly the uncapped output or refuses with "out of memory", except `studio series`. Its report
  is built after loading with allocations that cannot fail explicitly, so between the loader's need
  and the report's (64 and 128 MiB here, where `studio timeline` succeeded) it aborts with SIGABRT and
  writes nothing. A failed
  `record export` leaves its destination as it was, with no partial file.
- **Failed finalisation:** a sink that fails after N bytes, for N below the export's length, leaves
  a partial file that is rejected. The official reader rejected each of the 438 such N among the
  440 sampled in `verify_export.py`; Neuradix's own importer rejects every N in `exchange.rs`. At
  N equal to the length, every byte reached the sink but the final flush failed: the export reports the failure, and its caller must discard
  the file. `mcap_export roundtrip` deletes it. A failed import never finishes an export.

## Measurements

Debug builds on Linux 6.18 with 4 CPUs, Rust 1.94.1, peak RSS from GNU `time` (`%M`). Budgets were
declared in the harnesses before measuring. Workloads are from `generate.py --memory`: four channels
(`cdr` 64 KiB × 1, `protobuf` 4 KiB × 4, `flatbuffer` 256 B × 16, schemaless `json` 16 B × 4 per
group), 1 MiB chunks, data CRCs, separate log and publish times.

| Workload | Mode | Outcome | Peak RSS | Budget |
|---|---|---|---:|---:|
| rep-lz4-8mib (288 KB file, 2,425 messages) | Stream | Success, digest agrees | 4,708 KiB | 64 MiB |
| rep-lz4-128mib (4.5 MB file, 38,975 messages) | Stream | Success, digest agrees | 4,604 KiB | 64 MiB |
| rep-raw-128mib (136 MB file) | Stream | Success, digest agrees | 4,316 KiB | 64 MiB |
| dense-lz4 (200,000 × 16 B, one channel) | Stream | Success, digest agrees | 4,796 KiB | 64 MiB |
| rep-lz4-incompressible-32mib (34 MB file, 9,725 messages, every payload its own SHAKE-256 stream) | Stream | Success, digest agrees | 5,636 KiB | 64 MiB |
| index-at-cap (1,024 messages, one 2 MiB message index) | Stream | Success, digest agrees | 5,204 KiB | 64 MiB |
| index-at-cap | Archive | Success, digest agrees | 7,356 KiB | 64 MiB |
| rep-lz4-128mib | Archive | Success, digest agrees | 138,028 KiB | 192 MiB |
| rep-lz4-128mib, 8 MiB cumulative decoded cap | Stream | Refused: decoded bytes | 4,728 KiB | 64 MiB |
| rep-lz4-128mib, 8 MiB retained cap | Archive | Refused: retained bytes | 11,536 KiB | 64 MiB |
| rep-zstd-128mib | Stream | Refused: compression | 3,284 KiB | 64 MiB |
| rep-lz4-128mib with a flipped byte | Stream | Refused: chunk CRC | 4,628 KiB | 64 MiB |
| rep-lz4-128mib without its last 512 bytes | Stream | Refused: truncated | 4,744 KiB | 64 MiB |
| rep-lz4-128mib with DataEnd length 2⁶² | Stream | Refused: record bytes, before reading it | 4,736 KiB | 64 MiB |
| rep-lz4-128mib with a flipped byte | Archive | Refused: chunk CRC | 137,768 KiB | 192 MiB |
| rep-lz4-128mib | Round trip to a File | Success; independent digest agrees (135 MB output) | 5,232 KiB | 64 MiB |
| rep-lz4-128mib, sink failing at half and at the last byte | Round trip | Refused; independent reader rejects the partial file | 5,276 and 5,312 KiB | 64 MiB |
| 128 MiB into a 16 MiB output cap | Writer | Refused: output bytes, file deleted | 3,960 KiB | 64 MiB |
| rep-lz4-8mib | CLI `record inspect` | Success, 2,425 records and per-channel counts | 17,568 KiB | 64 MiB |
| index-at-cap | CLI `record inspect` | Success, 1,024 records and per-channel counts | 11,520 KiB | 64 MiB |
| rep-lz4-8mib | CLI `studio timeline`, `studio series`, `replay run` | Refused: legacy projection | 17,420 to 17,532 KiB | 64 MiB |
| rep-lz4-128mib | CLI `record inspect`, `studio timeline`, `replay run` | Refused: retained bytes (64 MiB) | 66,680 to 67,100 KiB | 96 MiB |
| rep-zstd-128mib | CLI `record inspect` | Refused: compression | 7,948 KiB | 64 MiB |
| Neuradix profile, 86,037 lineage records | Six CLI commands | Refused: retained bytes | 36,868 to 36,936 KiB | 96 MiB |
| Neuradix profile, 70,393 lineage records (60.6 MB accounted) | `record inspect`, `replay run`, `explain command`, `studio timeline`, `record export` | Success | 39,648 to 40,116 KiB | 256 MiB |
| As above | `studio series` | Success, 70,393 points | 145,180 KiB | 512 MiB |

The CLI rows for Neuradix-profile files come from `mcap_memory.rs`, which measures each run with GNU
`time` as `memory.py` does. Streaming from 8 to 128 MiB peaked 104 KiB lower,
against a 12 MiB allowance for growth. Release builds and other platforms were not measured.

## Library changes and migration

| Change | Who is affected | Migration |
|---|---|---|
| Message-index arrays are bounded by the record cap, not the per-map entries cap. A chunk with more than 4,096 messages of one channel was refused at the default cap, and with more than 65,536 at any setting; both are now accepted within the record cap | Producers of dense chunks, which were refused | None |
| A message index whose length is not a multiple of 16 bytes is refused as malformed by the preflight | None: the vendor parser refused it too | None |
| A message index is no longer parsed into entries after the preflight; its event and archive record keep the same bytes | None | None |
| A message index is no longer charged 128 bytes per entry. `McapArchive::retained_bytes()`, each event's `accounted_bytes` and `record inspect`'s `retainedBytes` are lower for a file with message indexes (`representative-lz4`: 92,818 before, 85,138 now), and the retained cap admits correspondingly more | Scripts that compare `retainedBytes` or `accounted_bytes` | Expect the lower figure |
| A record over the record cap is `ImportLimit { kind: "record bytes" }`, not `Mcap("... length exceeds limit")`. This includes a length above the 64 MiB ceiling and a long DataEnd or Footer: MCAP lengths are u64 and records may be extended, so none is malformed in itself | Code or scripts that matched the old message | Match the limit |
| An LZ4 chunk that advertises more than its blocks can hold is refused as malformed before its output is reserved, and one that decodes short is malformed, not `Io(UnexpectedEof)` | Code that matched the I/O error | Match the malformed-input error |
| A repeated schema is compared in place; a new one is copied after its charge is admitted | None | None |
| A refused allocation for a new schema's data, the archive's payload and index copies or its message and auxiliary lists, a decoded LZ4 chunk or the projection's record list is `Io(OutOfMemory)`, not an abort | Callers under memory limits | Handle the I/O error; other allocations can still abort (see [Residuals](#residuals)) |

No stored data or no_std crate changes. Within the limits, the CLI's only change is the lower `retainedBytes`.

## Tests and how to rerun

| Check | Command |
|---|---|
| Fixtures regenerate byte for byte | `/tmp/a06-fixtures/bin/python crates/record/tests/fixtures/generate.py --check --memory /tmp/a06-memory` |
| Exchange cases (12, each in a child with a 90-second deadline; the 13th test is the child entry point) and allocation refusals and peaks (5) | `cargo test --locked -p neuradix-record --test exchange --test exchange_memory` |
| Import memory, refusals and address-space sweeps | `cargo build --locked -p neuradix-record --example mcap_import_memory && cargo build --locked -p neuradix-cli`, then `/tmp/a06-fixtures/bin/python -I crates/record/tests/fixtures/memory.py target/debug/examples/mcap_import_memory /tmp/a06-memory --cli target/debug/neuradix` |
| Independent reader of exports | `cargo build --locked -p neuradix-record --example mcap_export`, then `/tmp/a06-fixtures/bin/python -I crates/record/tests/fixtures/verify_export.py target/debug/examples/mcap_export --workloads /tmp/a06-memory --cli target/debug/neuradix` |
| CLI UI-query memory (Linux) | `cargo test --locked -p neuradix-cli --test mcap_memory -- --nocapture` |

The brief's existing commands, `cargo test --locked -p neuradix-record --test import --test mcap
--test writer` and the two example builds, still pass. CI runs all of the above in the
*Independent MCAP fixtures and bounded import*, *Independent MCAP export and bounded writer memory*
and *Legacy scalar recording migration regressions and bounded CLI* steps.

## Residuals

- Some allocations are infallible. Outside this crate: the vendor parser's read buffer, which
  grows by doubling when a record is larger than any before it (so its allocation can approach
  twice that record and exceed the record cap: 2,098,784 bytes for a 1.8 MB record, above the
  example's 2 MiB cap), its parsed strings, maps and vectors
  (bounded by the record cap, maps also by the entries cap), and the `lz4` crate's 32 KiB decoder
  buffer, allocated for every LZ4 chunk. Inside this crate: the definition, metadata and
  per-channel-count maps, metadata names, and the projection's manifest parse and channel maps,
  bounded by the state and count budgets. Under an address-space cap any of them can abort the
  process. For the workloads measured that happened only within 3 MiB of the start-up floor. In a
  file whose largest record comes late it happened at 39 and 40 MiB, far above the floor
  (above). A proposed follow-up allocates the read buffer at its largest size before the first
  record, behind a fallible check. That costs about the record cap in resident memory per import
  and needs review.
- The CLI's work after loading is not fallible: `studio series` can abort under a cap that the
  load fits in. Its report is bounded only through the retained cap. A points cap or a streamed
  report for Studio is open, as M02.08 recorded.
- Studio, replay, explain and export accept only the Neuradix profile, and refuse a foreign file
  only after materializing it.
- A file with neither a data CRC nor Statistics cannot reveal a removed chunk to any reader.
  Records outside chunks in the data section (messages, definitions, metadata and the header) are
  protected only by the data CRC, which the official writer omits by default.
- Only uncompressed and LZ4 chunks are supported. Measurements are debug builds on one Linux host.
  The fixtures and workloads are synthetic, not recordings from a customer system.

## Customer scale pending

Actual customer scale is not observed and stays pending, keeping ACC-08 partial.

- **Missing evidence:** from a reference or customer system, the message size and rate
  distribution per channel, the channel count, chunk size and compression, CRC, Statistics and
  index settings, recording length and file size, and the producer and its version.
- **Who supplies it:** the M01 product owner, from the reference system chosen in M01.02 or a
  customer interview (MI register), to be named.
- **Rerun:** add the observed profile to `MEMORY_CHANNELS` and `representative_memory` in
  `generate.py` (or a sibling workload), regenerate with `--memory`, and run `memory.py` and
  `verify_export.py --workloads` with their budgets declared before measuring. Record the results
  here and in Delivery Status.
