# RFC-0015 — Recording and Deterministic Replay

- Status: Accepted (partially implemented — foundation increment 2)
- Authoritative spec: [Functional Specification v0.5](../Neuradix_Robotics_Platform_Functional_Specification_v0.5.md) §24, §7.6; complements RFC-0003
- Crate: `neuradix-record`

## Problem

Deterministic replay is the platform's headline differentiator. To reproduce a
run, a recording must capture not just samples but enough context (channels,
schema identities, clock domains, provenance) to interpret them, and replay must
be verifiable — two replays of the same recording must be provably identical.

## Scope

Implemented in this increment: a native, self-describing recording container; a
payload-agnostic codec; a deterministic replay digest; and `neuradix record
inspect` / `neuradix replay run` (with `--expect-digest` wiring exit code 9).
MCAP now has bounded uncompressed streaming writing and bounded semantic import; see
[RFC-0021](RFC-0021-MCAP-Recording-Backend.md). Out of scope: live
`record start/stop` against a running graph, branch and
counterfactual replay, and a recording-driven replay clock feeding a live graph.

## Proposed decision

### Native container format (version 1)

```text
magic    : "NRXREC"  (6 bytes)
version  : u8        (= 1)
manifest : u32 length (LE) + UTF-8 JSON manifest
records  : repeated { u16 channel_id, u64 sequence, u8 clock_domain_code,
                      i128 nanos (LE), u32 payload_len (LE), payload bytes }
```

Fixed little-endian, length-prefixed, so recordings round-trip byte-for-byte.
Clock-domain codes are the stable `ClockDomain::code()` values from RFC-0003.
Parsing is fully bounds-checked and never panics; truncated or corrupt input is
a typed `RecordError::Truncated`/`BadMagic`/`UnsupportedVersion`.

### Manifest

Captures `formatVersion`, `writer`, `channels` (id, name, **schema identity**,
clock domain), `software` provenance, optional `seed` and `note`. Schema
identities tie every channel back to its content-addressed contract (RFC-0002).

### Codec

`RecordCodec { encode; decode }` keeps serialization out of the recorder, so the
format does not prematurely commit to a wire encoding. Codecs must be
deterministic (`decode(encode(m)) == m`, identical bytes each time).

### Replay digest

`replay_digest(&recording) -> "sha256:<hex>"` hashes, in order, every record's
channel id, sequence, domain, timestamp and payload (manifest excluded, so
provenance notes don't perturb behaviour). Equal recordings ⇒ equal digest;
any behavioural change ⇒ different digest. `neuradix replay run --expect-digest`
returns exit code **9** (determinism/replay mismatch) when the digest differs.

### Backend neutrality

`NativeRecordWriter`/`NativeRecording` are the first backend. MCAP is the second:
the [RFC-0021](RFC-0021-MCAP-Recording-Backend.md) backend arrived with
development increment `d653866` (PR #7), and the historical `McapRecording`
implements `Recording`. WP-A06 adds bounded import (PR #14) and the bounded
uncompressed streaming writer `McapStreamWriter` (PR #15), which also backs
`McapWriter`. `McapArchive`/`import_mcap` preserve full external schemas and both
source/log times. Checked conversion rejects data the one-timestamp trait cannot
represent. Generic import does not invent clock provenance or imply replay execution.

## Public interfaces affected

`neuradix-record`: `RecordingManifest` (+ `ManifestBuilder`), `Channel`,
`SoftwareId`, `RawRecord`, `RecordCodec`, `NativeRecordWriter`,
`NativeRecording`, `replay_digest`, `RecordError`. CLI: `record inspect`,
`replay run`. `neuradix-time`: `ClockDomain::code`/`from_code`.

## Alternatives considered

- **Adopt MCAP now.** Deferred: it adds an external dependency and container
  complexity before the neutral surface and determinism story are proven. MCAP
  becomes a backend behind the same interface.
- **Record typed values directly (bake in serialization).** Rejected: keeping
  payloads opaque via a codec avoids committing to a wire format prematurely.
- **Include the manifest in the replay digest.** Rejected: provenance/notes are
  non-behavioural and should not change a behavioural equivalence check.

## Safety and security implications

Recordings capture schema identities and software provenance, supporting the
evidence chain (§3.11) and turning a field incident into a replayable artifact.
The parser is panic-free and bounds-checked against malformed/hostile input.
Recording preserves — never relaxes — clock-domain semantics.

## Compatibility implications

The container is versioned (`magic` + `version`); a new layout bumps the version
and readers reject unknown versions cleanly. Clock-domain codes are part of the
wire format and are fixed. Manifest fields may be added additively (serde
tolerates unknown/missing optional fields).

WP-A02.2 (integrated, PR #31) adds the first such field: an optional
per-channel `wire` object (`codec_id`, `wire_id`). It is omitted when absent, so
earlier manifests serialize unchanged and `FORMAT_VERSION` stays 1. Its absence
means the payload codec is not recorded; it never implies the legacy
declaration-order scalar codec. The replay digest still excludes the manifest.
Legacy scalar payloads are converted only by the explicit, provenance-checked
migration in `neuradix_record::legacy_scalar`; see the
[migration evidence](../implementation/WP-A02-Legacy-Recording-Migration.md).

## Testing strategy

`crates/record/tests/roundtrip.rs`: byte-for-byte round trip (payloads,
timestamps, domains, manifest), digest determinism and sensitivity, and rejection
of bad-magic/truncated input. `crates/cli/tests/record.rs`: `record inspect`,
`replay run` success, and the exit-code-9 mismatch path. The `minimal-depth-stream`
example records its run and verifies replay fidelity at runtime.

## Unresolved questions

- Broader MCAP interchange/scale qualification and compressed writing; attachments remain unsupported.
- Live `record start/stop` against a running graph and a recording-driven replay
  clock that re-drives components in lockstep.
- Branch and counterfactual replay (§24.4) and partial-graph replay.

## WP-A07 single-processor program replay

`neuradix-runtime::replay` adds a separate reusable runner. A `ReplayCase` owns
admitted configuration bytes, seed, evaluation schedule, source data and expected
per-tick byte batches. A trusted `ReplayProgram` factory constructs a fresh
`Processor<Input=ReplayInput, Output=Vec<u8>>` for every invocation of `run_replay`.
The selected code actually executes under a private ManualClock; source timestamps
remain metadata and never position that clock. Equal times preserve caller order;
domain mismatch, regression and overflowing adjacent elapsed time reject admission.

Comparison is exact bytes at each tick/output position: no numeric tolerance,
sorting, resynchronization or closed-loop inference. Missing/extra/changed outputs
produce bounded diagnostics and an explicit mismatch outcome. Initialization,
processor and returned-batch failures cannot become matches. Reports preserve
invocation counts, implementation type and a bounded UTF-8 error prefix. An empty
case initializes but reports zero process calls; its match is not execution evidence.

Case labels are caller-declared, checked against the selected factory label; Rust
type names are compiler diagnostics, not binary identity or authentication. Trusted
factories must honor configuration/seed and isolate state; arbitrary ambient I/O,
shared state, allocation and blocking cannot be prevented by an in-process trait.
Returned Vec batches are checked after the component allocates them. Use external
supervision and keep this host facility outside conventional local-control execution.

`run_lockstep`, recording formats and the `replay run` CLI digest semantics stay
compatible. A recording adapter must decode the selected input format and provide
an explicit evaluation schedule without inventing clock relationships. General
graph re-execution and closed-loop/counterfactual outcomes remain deferred.
See [A07 policy, limits and evidence](../implementation/WP-A07-Program-Replay-Runner.md).

## A06 bounded native read amendment (Proposed)

- Status: Proposed in milestone step M02.08, not adopted. Proposed owner: Data/recording;
  independent reviewer: Runtime/test. Adoption goes through design review; this amendment does not
  approve itself. The code it describes is built and in review on a branch; it is not integrated.

Every command that loads a recording (`record inspect`, `replay run`, `record export`,
`explain command`, `studio timeline` and `studio series`) and `record migrate` read native input
through one bounded path, `NativeRecording::from_file`, under `NativeReadLimits`:

- at most 256 MiB of container bytes, 1,048,576 records and a 16 MiB manifest by default. The byte
  and record caps are checked while reading and decoding, as in WP-A02.3; the manifest cap is new,
  checked after the manifest's length is known to be present and before it is decoded, so a length
  past the end of the input stays a `Truncated` error;
- a regular file longer than the byte cap is refused from its size, before anything past the
  caller's format probe is read; a pipe or other stream is refused one byte past the cap, so it
  may cost the cap in memory first, as may any refusal found while decoding, a manifest over its
  cap included;
- a read buffer that cannot grow is an I/O out-of-memory error, not a limit, so an allocation
  failure is never reported as a bad recording.

`NativeRecording::from_bytes` keeps no limits, because its caller already holds the bytes. The CLI
reads native input only through `from_file`, and a test fails if `from_bytes` or `from_reader` is
used there. Native input is no longer rewound after its eight-byte probe, so it may come from a
pipe; MCAP input still is rewound, so it still needs a seekable file.

CLI policy: the six commands gain `--max-input-bytes` and `--max-records`, as `record migrate` has,
which can only lower the defaults and apply to native input only; MCAP input keeps
`McapImportLimits`. A native recording over a cap is refused with exit 1 and
``invalid recording `<path>`: native recording <kind> limit exceeded (<limit>)``, where `<kind>` is
`input bytes`, `records` or `manifest bytes`. Before this amendment the six commands read such a
file whole. Library callers that need more call `NativeReadLimits::new` and
`with_max_manifest_bytes`. A manifest that lists a channel id more than once costs one lookup per
entry, and reports are unchanged: `studio timeline` repeats the first entry's summary for each
repeated entry, and `record inspect` lists each entry as written. Where `explain command` used
to panic on an instant its JSON report cannot hold (outside the signed or unsigned 64-bit range),
it now gives exit 2 for `--at` and exit 1 for a chosen record; every earlier error is unchanged.

Alternatives considered: a size check alone (a pipe or a growing file has no reliable size); a
memory map (needs unsafe code, which the crates forbid, and a file truncated underneath faults);
and streaming record decoding (the `Recording` trait hands out a slice of every record, so all
records are held in any case). Details, measurements and residuals:
[WP-A06 bounded native reads](../implementation/WP-A06-Bounded-Native-Read.md).
