# RFC-0021 — MCAP Recording Backend

- Status: Partially implemented; bounded import and uncompressed writer increments under WP-A06
- Authoritative plan: [Implementation Plan v0.4](../Neuradix_Implementation_Plan_v0.4.md)
- Crate: `neuradix-record`; CLI: `record inspect`, `record export`
- Related: [RFC-0015](RFC-0015-Recording-and-Deterministic-Replay.md)
- Evidence: [bounded import](../implementation/WP-A06-Bounded-MCAP-Import.md), [bounded writer](../implementation/WP-A06-Bounded-MCAP-Writer.md), [exchange qualification](../implementation/WP-A06-MCAP-Exchange-Qualification.md) (M02.09, integrated at `a252d9b`, PR #50; late-abort fix in review, PR #51)

## Problem and decision

The original uncompressed MCAP reader silently ignored unsupported records,
including message-bearing chunks. It discarded full schemas, encodings and
publishing times; whole-file loading had no resource policy. A matching local
writer/reader round-trip did not demonstrate external interchange.

Replace import with pinned maintained `mcap 0.25.0` parsing, wrapped in validated
resource limits and allocation-free field preflight. Emit chunks from the parser
without automatic expansion. Support uncompressed chunks and capped LZ4 decoding
through `lz4 1.28.1`; reject other compression and unsupported records explicitly.
Validate available CRCs, section structure, summary offsets and definition
references. Index bodies are retained opaquely and never used to skip data.

## Semantic surface and bounded ownership

`McapImportLimits` is private and validated. It bounds file bytes, record/message
sizes and counts, chunk expansion (per chunk and total), schema/channel counts,
map entries, persistent definitions and retained archive storage. Exact defaults,
ceilings, decoder scratch and measured RSS limitations are in the evidence.

`import_mcap(Read, limits, visitor)` synchronously yields borrowed events. The
visitor provides backpressure; no queue or background task exists. Caller-owned
copies are outside the streaming budget. Events are provisional until successful
EOF and CRC validation. Callers must not commit irreversible effects from a
prefix. Arbitrary blocking readers/callbacks require external supervision.

`McapArchive` offers bounded materialization and preserves header declarations,
full schemas, opaque schema/message encodings, payloads, metadata, sequences and
both raw `u64` nanosecond times. Their epochs and clock relationship remain
producer-defined; no missing clock label is invented. Supported encodings are
retained, not decoded. Unknown/private opcodes, attachments, additional record
fields and unsupported chunks produce explicit errors, never silent omission.
Identical definitions normalize; conflicting IDs/named metadata reject.

## Compatibility and writer boundary

The historical `Recording` trait represents a Neuradix manifest and one timestamp
per message. `McapArchive::try_into_recording` checks whether this projection is
faithful. It requires the historical Neuradix profile, matching schemas and clock
metadata, equal source/log times, supported manifest fields and no extra metadata
or indexes that would be lost. Generic external archives use the new surface.

`McapRecording::from_bytes` retains its signature but applies default bounds and
strict conversion. `from_reader` permits explicit validated limits. Existing
Neuradix recordings within those limits preserve their manifests and replay
digests. MCAP inspect uses bounded File input and exposes generic metadata;
unsupported legacy digest conversion is reported as null. Replay/explain/export
reject unrepresentable conversion. Native loading is unchanged here; M02.08 (integrated,
PR #49) bounds it separately, and its RFC-0015 A06 amendment is Proposed.

`McapStreamWriter<Write>` wraps the same pinned maintained implementation, with
chunks, seeking and indexes disabled. `McapWriteLimits` privately validates output
bytes, record/payload/string sizes, record/message/definition/map counts and
accounted state. Admission sizes data without allocation and reserves DataEnd,
Statistics, Footer and magic before writing. Borrowed payloads go directly to the
sink with synchronous backpressure; definitions and bounded counts are retained.
The upstream finish path makes bounded definition copies, included in the storage
analysis. Streaming alone is not an allocation or latency guarantee.

The summary contains one Statistics group. Schema/channel definitions remain in
the data section, so readers must support sequential unindexed input. Footer
summary_start points to Statistics; summary_offset_start is zero. Data and summary
CRCs are computed using the specification's ranges. There are no compression or
seeking/index claims. All supplied supported fields and clock labels are preserved;
unknown encodings remain opaque. No clock relationship or authority is inferred.

Every operation error latches failure. Finish consumes the session and reports
I/O/flush errors; it cannot be retried into success. Drop/abort explicitly suppress
the upstream writer's automatic finish. Prefixes and even complete-looking files
after a flush error remain provisional; only successful finish authorizes publish.
An arbitrary blocking Write/flush requires external supervision. Flush does not
promise power-loss durability. Caller Vec sinks retain their own output.

`McapWriter` retains legacy signatures, gains `with_limits`, and streams instead of
buffering. It emits validated manifest definitions at initialization in manifest
order. Unknown channels, invalid domains, domain disagreement, sequence overflow,
negative/out-of-range timestamps and oversized manifests reject. The legacy single
timestamp fills both raw times; use the generic API for distinct times/full schemas.
Existing valid manifests and record digests survive, while new file bytes change.
CLI export writes a temporary sibling, renaming only after finish succeeds. Existing
destinations survive failures; filesystem replacement semantics remain platform
specific. Input materialization is unchanged by this writer increment.

Historical 0.0.1 summary repetitions interleave schemas/channels. Import keeps its
narrow profile/library exception, matching definitions and no summary-offset section.
New output does not use that exception. The import follow-up checks every nonzero
per-channel statistic, and projection/inspection use indexed counts/domains.

## Alternatives and evidence

The earlier decision to keep a handwritten reader is superseded by WP-A06.
Unrestricted upstream automatic decompression also fails the required allocation
policy; explicit preflight and capped decoding remain necessary. Silently mapping
foreign metadata/times to the old Recording interface is rejected as lossy.

Pinned official Python-generated fixtures establish the import side of independent
container exchange: uncompressed records/chunks and LZ4, with complete schemas,
metadata and separate source/log times. Timed adversarial tests and Linux peak-RSS
workloads check declared bounds. Local round-trips remain compatibility evidence.
The evidence document records exact verification and unsupported platforms.
M02.09 (integrated at `a252d9b`, PR #50) adds representative multi-channel profiles, the official
reader of a full round trip, a detection matrix for the CRC and Statistics a file
carries, constrained-memory and failed-finalisation checks and separate streaming,
archive and UI-query limits. Message-index arrays are bounded by the record cap
rather than the map-entries cap; exact limits stay in the evidence.

## Remaining acceptance and safety

Uncompressed streaming writing and independently decoded supported exports have
bounded-increment evidence. Wider interchange/scale qualification, compressed
writing and general replay execution remain separate work. MCAP container
support does not establish decoded ROS/viewer interoperability. Recording import
runs outside conventional local control and grants no command authority. A04/A05
regressions and independent no_std/AVR checks remain required. WP-A06/ACC-08 are
partial and Gate A is open.
