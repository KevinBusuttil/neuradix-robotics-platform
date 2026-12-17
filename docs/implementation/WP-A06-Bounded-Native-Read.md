# WP-A06: Bounded native recording reads

**Status:** built in milestone step M02.08 and integrated on `main` at `a9ee98e` (PR #49); its
[`main` CI 49888961616](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49888961616)
passed. The independent Runtime/test review is pending. Host software only. WP-A06 and ACC-08
stay partial: M02.09 qualifies independent MCAP exchange. Proposed owner: Data/recording. Proposed
independent reviewer: Runtime/test ([M01 decision record, section
7](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages)).
No role holder is confirmed.

**Rule 2.** The Runtime/test role owns A07, whose step M02.10 has not started, so it has no pending
M02 change, and this step alters none of its work. A07's replay is a consumer of these readers:
`replay run` and the library reader change here. Rule 5 lets Data/recording and Runtime/test review
each other's packages.

Plan reference: [WP-A06](../Neuradix_Implementation_Plan_v0.4.md#wp-a06). Acceptance named in the
M01 record for M02.08 and M02.09: all six native entry points are bounded; an independent reader
agrees; memory stays within budget for success and refusal; no message is lost silently. This step
covers the first and third; M02.09 covers the independent reader.

## The gap this step closes

The CLI loaded a recording through one shared function, `load` in `crates/cli/src/app/record.rs`.
For native (`.nrec`) input it called `read_to_end` with no cap and decoded with
`NativeRecording::from_bytes`, which accepts any number of records and any manifest. Six commands
use that function: `record inspect`, `replay run`, `record export`, `explain command`,
`studio timeline` and `studio series`. Only `record migrate` had a bounded native reader
(`NativeRecording::from_reader`, WP-A02.3), and even it read a regular file up to its cap before
refusing it. The tree has no other caller of `load`, and no other CLI code decodes native input.

Measured before this step on this host (release build of `main` at `40e1a4f`): a valid
256 MiB + 1 byte recording was accepted by `record inspect`, `replay run` and `studio timeline`
with peaks of 515.4 to 515.5 MiB; a 16 MiB manifest that lists 129,110 lineage channels, id 0 63,575 times
of them, with 1,024 records on id 0, was killed by the kernel in `explain command` after 24.8 s at
13.3 GiB, and took 8.5 s in `studio timeline`.

## Design

**One bounded reader in the library.** `NativeRecording::from_file(file, probe, limits)` takes an
open file, the bytes the caller has already read from its start to identify the format (the
probe) and `NativeReadLimits`:

1. If the file is a regular file longer than `max_bytes`, it is refused from its metadata, before
   anything past the probe is read, with the same error the streaming bound gives.
2. Otherwise the probe and the rest of the file are read through `from_reader`, which reads 64 KiB
   chunks into a buffer whose capacity never exceeds `max_bytes + 1` and refuses one byte past the
   cap. That bound also holds if a regular file grows after the check, and for a pipe, whose size
   is not known.
3. Decoding refuses more than `max_records` records and, new here, a manifest longer than
   `max_manifest_bytes`. The manifest cap is checked once the manifest is known to be present and
   before it is decoded, so a length that runs past the end of the input is still reported as a
   truncation.

A read buffer that cannot grow is reported as `RecordError::Io` with
`io::ErrorKind::OutOfMemory` (`recording i/o error: out of memory`). Before this step it was
reported as the byte limit, which named a valid recording as over its cap when the process was
short of memory. `from_bytes` keeps no limits, because its caller already holds the bytes.

| Limit | Default and maximum on the command line | Library |
|---|---|---|
| Container bytes | 256 MiB (268,435,456); `--max-input-bytes` 1..=268,435,456 | `NativeReadLimits::new` |
| Records | 1,048,576; `--max-records` 1..=1,048,576 | `NativeReadLimits::new` |
| Manifest bytes | 16 MiB (16,777,216); no flag | `NativeReadLimits::with_max_manifest_bytes`, non-zero |

**The CLI path.** `load(file, limits)` opens the file once and reads an eight-byte probe. Native
input goes to `from_file` without being rewound, so native input may come from a pipe such as
`/dev/stdin`. MCAP and unrecognized input are rewound, as before, so their diagnostics are
unchanged and MCAP still needs a seekable file. `record inspect` now opens the file once. The six
commands share one flattened `NativeLimitArgs` with the two flags; `record migrate` keeps its own
flags and passes its limits to `from_file` too. A test reads every source file of the CLI and fails
if `NativeRecording::from_bytes` or `from_reader` appears, or if `from_file` is used anywhere but
the shared loader and `record migrate`.

**Linear work for repeated channels.** A manifest may list a channel id more than once. Three
reports did work for each listing that grew with the number of records, which a bounded manifest
alone does not stop. Their output is unchanged:

- `record inspect` counted each listed channel's records with a scan of all records; it now counts
  every channel in one pass.
- `explain command` decoded every lineage record once per listing of its channel and kept all of
  them; it now groups the lineage records by channel in one pass, reads each id once in the order
  it was first listed, decodes each record once and keeps only the nearest. The first of equally
  near records still wins, and a corrupt record is still reported even when it would not be
  chosen. The distance now uses `abs_diff`, so an instant far from `--at` no longer overflows.
  The report holds instants as JSON numbers, which serde_json limits to the signed or unsigned
  64-bit range, and building it used to panic (exit 101) outside that range. Where the report is
  built, `--at` outside it is now a usage error (exit 2) and a chosen record outside it an error
  (exit 1), each naming the instant; a record outside the range that is not chosen does not
  matter, and every earlier error keeps its message and exit code.
- `studio timeline` looked up each listed channel with a scan of the manifest and summarized each
  listing again; `Inspection::timeline` now indexes the manifest once, takes each id's name from
  its first listing as `RecordingManifest::channel` does, and summarizes each id once.

## Compatibility

Recorded in the [CLI specification](../Neuradix_CLI_Command_Specification_v0.2.md) and the
Proposed RFC-0015 amendment:

| Change | Who is affected | Migration |
|---|---|---|
| The six commands refuse a native recording over 256 MiB, over 1,048,576 records or with a manifest over 16 MiB: exit 1, no data, ``invalid recording `<path>`: native recording <kind> limit exceeded (<limit>)`` | Users of larger native recordings, which were read whole before | Split the recording, or read it through the library with larger `NativeReadLimits` |
| `record migrate` also refuses a manifest over 16 MiB | As above | As above |
| New `--max-input-bytes` and `--max-records` on the six commands, lower-only, native input only | None | Additive |
| Native input from a pipe is read; it used to fail with `Illegal seek` | None | Additive |
| Where `explain command` used to panic (exit 101) on an instant outside -9,223,372,036,854,775,808 to 18,446,744,073,709,551,615, `--at` is exit 2 and a chosen lineage record exit 1, with a diagnostic | None: only the panic changes | None |
| A buffer that cannot grow is an I/O out-of-memory error, in `record migrate` too, not a limit | Scripts that matched the limit text under memory exhaustion | Match `out of memory` |
| `NativeReadLimits` has a manifest cap; `from_reader` applies it | Library callers whose manifests exceed 16 MiB | Call `with_max_manifest_bytes` |
| New `NativeRecording::from_file`, `NativeReadLimits::DEFAULT_MAX_MANIFEST_BYTES`, `with_max_manifest_bytes` and `max_manifest_bytes` | None | Additive |

Recordings within the caps give the same reports, replay digests and exported bytes as before. MCAP
input, short, truncated and malformed input, unreadable paths and directories keep their messages
and exit codes, and a failed export still leaves an existing destination untouched and no
temporary file. The stored format, `from_bytes` and the no_std crates do not change.

## Memory budget

Declared for one command on one native recording within the default caps, peak resident set size
on Linux:

| Case | Budget | Basis |
|---|---|---|
| A regular file over the byte cap | 8 MiB | Refused from its size; nothing is buffered |
| Any other refusal, a manifest over its cap included, and success for `record inspect`, `replay run`, `record export`, `explain command` and `studio timeline` | 640 MiB | The read buffer (at most the byte cap) plus the decoded records (their payloads, at most the byte cap, and about 100 bytes of bookkeeping each, at most 1,048,576 of them); reports from a manifest at its cap fit inside |
| Success for `studio series` | 2 GiB | As above plus the report, about 1.2 KiB a point (residual below) |

The manifest cap bounds decoding and the reports built from the manifest, not reading: like every
refusal found while decoding, a manifest over the cap is refused once the whole input, at most the
byte cap, has been read. Only a regular file over the byte cap is refused before it is read.

`record export` also stops at the MCAP writer's own budget (64 MiB of output, 1,000,000 messages, 1
MiB a message, 4,096 channels and 64 KiB of manifest JSON), so at the default native caps a large
recording is read and then refused by the writer, with the destination intact.

## Measurements

Release builds of this branch and of `main` at `40e1a4f`, on Linux 6.18.44 with 4 CPUs and 15 GiB,
Rust 1.94.1, one run each, peak RSS and elapsed time from GNU `time`. The recordings were made by a
script; its lineage payloads are a `CommandLineage::to_json_bytes` payload re-serialized with a new
trace and time:

- *bytes*: 8 lineage records and 268 records of 1,000,000 bytes, 268,011,011 bytes;
- *mixed*: 1,048,576 records of 224 bytes, 267,387,202 bytes;
- *lineage*: 872,264 lineage records, 268,435,411 bytes;
- *records*: 1,048,576 records, 1,024 of them lineage and the rest empty, 32,783,507 bytes;
- *manifest*: a manifest of exactly 16 MiB listing 129,110 channels (65,536 ids, then id 0 again)
  and 1,024 lineage records;
- refusals: a zero-filled sparse file of 256 MiB + 1 byte with a native header, a valid recording
  of 256 MiB + 1 byte (the legacy fixture's manifest and one large record), 1,048,577 records as
  in *records*, a manifest of 16 MiB + 1 byte as in *manifest*, and the same file padded with 251
  records of 1,000,000 zero bytes to 268,094,082 bytes, just under the byte cap.

Peak RSS in MiB (seconds) for success, then refusal. *Same* means the same result before and after.

| Recording | inspect | replay run | export | explain | timeline | series |
|---|---|---|---|---|---|---|
| bytes | 515.9 (0.50) | 516.1 (0.52) | 516.1, writer output limit, same | 516.0 (0.27) | 516.1 (0.30) | 516.2 (0.26) |
| mixed | 578.8 (0.58) | 579.0 (0.55) | 578.9, writer output limit, same | 578.9, no lineage, same | 578.8 (0.40) | 578.8, no lineage channel, same |
| lineage | 566.0 (0.51) | 566.0 (0.54) | 566.0, writer output limit, same | 566.1 (0.96); before 829.2 (1.32) | 565.9 (0.39) | 1,621.1 (2.18); before 1,621.0 (2.06) |
| records | 115.6 (0.14) | 115.4 (0.12) | 115.4, writer message limit, same | 115.5 (0.11) | 115.6 (0.13) | 115.5 (0.11) |
| manifest | 272.1 (0.30) | 52.0 (0.05) | 51.9, too many channels for MCAP, same | 52.1 (0.06); before killed at 13,630.8 (24.78) | 376.6 (0.64); before 376.0 (8.47) | 52.0 (0.05) |
| through a pipe: bytes | 516.0 (0.56) | 516.1 (0.59) | not run | 516.2 (0.32) | 516.3 (0.37) | 516.2 (0.33) |

| Refused recording | Each of the six commands, and `record migrate` | Before |
|---|---|---|
| Sparse 256 MiB + 1 byte | 3.7 to 4.0 MiB, 0.00 s, input bytes limit | 259.4 to 259.6 MiB, then a manifest error (the zeros are not a manifest); `record migrate` refused at the byte cap |
| Valid 256 MiB + 1 byte (inspect, replay run, timeline) | 3.4 to 3.5 MiB, input bytes limit | Accepted at 515.4 to 515.5 MiB |
| 1,048,577 records | 115.4 to 115.6 MiB, 0.07 to 0.09 s, records limit | Accepted at about 115 MiB, except export (writer limit) and `record migrate` (same refusal) |
| Manifest of 16 MiB + 1 byte | 20.0 to 20.1 MiB, 0.01 s, manifest bytes limit | Accepted, except export (too many channels); explain killed at 13,630.8 MiB; `record migrate` went on to its provenance |
| The same, padded to 268,094,082 bytes | 259.4 to 259.6 MiB, 0.14 to 0.16 s, manifest bytes limit; an existing export destination intact | Not run |
| Through a pipe: sparse 256 MiB + 1 byte (inspect, replay run) | 259.8 to 259.9 MiB, 0.19 to 0.20 s, input bytes limit | `Illegal seek` |

Every case is within the declared budget. The largest read-bound peak is 579.0 MiB, for the mixed
recording. The CI test `native_memory` refuses the sparse file in the six commands and
`record migrate` on a debug build and requires the children's peak to stay under 64 MiB; on this
host the refusals peaked at 7.9 MiB (8,044 KiB) and the small successes after them at 8.3 MiB.

## Tests

| Target | What it checks |
|---|---|
| `neuradix-record:bounded_native` (10, 6 new) | A sparse file one byte over the default cap is refused from its size with the file offset still at the probe and no allocation of 64 KiB or more; a small cap accepts the exact length and refuses one byte less without reading; a buffer that cannot grow (a per-thread allocator refusing requests over 1 MiB) is `Io(OutOfMemory)`; the manifest cap at exact and one-over, truncation before the cap, a `u32::MAX` length, validation and defaults; the record cap reached before a partial trailing record; `from_file` against `from_bytes` on every prefix with probes of 0, 6 and 8 bytes, and the replay digest; a pipe fed in 3-byte writes at the exact limits, one byte under and one record under |
| `neuradix-cli:native_bounds` (14) | For all six commands: valid input at the defaults and at exactly its size and record count gives the same data, digests and exported bytes; one byte or one record under, and `1 1`, refuse with the exact message, no data, the export destination intact and the directory unchanged; `u32::MAX` manifest and payload lengths; every cut for `replay run` and 12 cuts for all six against the library's verdict; files of 0, 1 and 6 to 11 bytes, a directory and a missing path; out-of-range flags exit 2 and the maxima are accepted; native input from `/dev/stdin` in 1 to 7-byte writes; MCAP ignores the flags and still needs a seekable file; at the default caps, a recording of exactly 1,048,576 records and one with a manifest of exactly 16 MiB accepted by five commands and stopped by the MCAP writer's own limits in export, and one record or manifest byte more refused by all six, each with an existing export destination intact; 100,000 listings of one channel with 200,000 lineage records in inspect, explain and timeline under a 60 s deadline; the pinned legacy fixture's digest; and the source check above |
| `neuradix-cli:native_memory` (1, Linux) | The sparse file refused by the six commands and `record migrate`, then a small valid recording in the six, all under 64 MiB peak |
| `neuradix-cli:explain` (9, 5 new) | Equally near commands on two lineage channels resolve to the first listed one; an instant beyond `i128` from `--at` does not overflow; a corrupt lineage record on a later-listed channel is reported even when a valid one is nearer; `--at` and a chosen record at either end of the reportable range are reported exactly, and one past either end, the ends of `i128` and 2^100 ns are exit 2 for `--at` and exit 1 for a record, with the exact message; an unreportable `--at` keeps the earlier errors of a missing file, a recording without lineage and a corrupt lineage record |
| `neuradix-studio:inspection` (13, 1 new) | A manifest listing ids several times repeats the first listing's summary, against a manifest without repeats |

## Trust assumptions and residuals

- `studio series` builds its whole report in memory, about 1.2 KiB a point, so a recording of
  lineage records at the byte cap peaks at 1.58 GiB. This step did not change it; a points cap or a
  streamed report is open.
- A pipe or other stream is refused only one byte past the byte cap, so its refusal costs the cap
  in memory. A regular file's size check is a fast path; the streaming bound is what holds. Any
  refusal found while decoding, a manifest over its cap included, likewise costs the input read
  so far, at most the byte cap.
- The budget is per process. Two commands on two large recordings use twice as much.
- Reports for a manifest at its cap are large: `record inspect` and `studio timeline` print every
  listing, about 129,000 entries here.
- MCAP input keeps the import budgets of WP-A06's bounded import; MCAP from a pipe still fails.
- M02.09 (integrated at `a252d9b`, PR #50; see
  [MCAP exchange qualification](WP-A06-MCAP-Exchange-Qualification.md)) adds the independent
  reader. Broader interchange and scale qualification under ACC-08 and the independent
  Runtime/test review remain.

## Verification

Recorded in [Delivery-Status, M02.08](Delivery-Status.md#m0208--wp-a06--bound-all-native-recording-entry-points).
