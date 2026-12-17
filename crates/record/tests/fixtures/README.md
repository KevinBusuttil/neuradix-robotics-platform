# Independent MCAP fixtures

`generate.py` uses the official Python `mcap.writer.Writer`, with versions pinned
in `requirements.txt`: mcap 1.3.1, lz4 4.4.4 and zstandard 0.23.0. No Neuradix
writer is involved. Hex files encode exact binary MCAP bytes; `provenance.json`
records their SHA-256 hashes. Regeneration is checked byte-for-byte in CI.
`generate.py`, `memory.py` and `verify_export.py` use no `assert`: each check exits
non-zero and names what failed, also under `python -O` or `PYTHONOPTIMIZE`.

Create the venv with Python 3.13, which CI pins, or 3.12. The pinned lz4 4.4.4 cannot be
imported on Python 3.14, so `generate.py` would fail there with
`UnsupportedCompressionError: lz4`.

```sh
python3.13 -m venv /tmp/a06-fixtures
/tmp/a06-fixtures/bin/pip install -r crates/record/tests/fixtures/requirements.txt
/tmp/a06-fixtures/bin/python crates/record/tests/fixtures/generate.py --check --memory /tmp/a06-memory
```

Three supported files carry identical semantic data, with uncompressed records,
uncompressed chunks or LZ4 chunks. They contain a complete custom schema, two
channels (one schemaless), opaque encodings/payloads, channel and named metadata,
three messages including empty data, duplicate zero sequences, `u32::MAX` and
`u64::MAX`, unequal logging/publishing times, data/chunk/summary CRCs and indexes.
Zstandard and attachment fixtures demonstrate explicit unsupported results.

The six `representative-*` files (M02.09) share one content: five schema languages, eight channels
(two sharing a schema, one schemaless, one declared with no messages), three metadata records and
60 messages with separate, out-of-order and extreme log and publish times, a wrapping sequence and a
message larger than the 1 KiB chunk size. They differ in layout: uncompressed records, raw chunks,
LZ4 chunks, LZ4 without a data CRC (the writer's CRC default), LZ4 with no summary, Statistics or
indexes, and Zstandard (the writer's compression default, refused). `representative.json` is the
generator's statement of their content and message digest; `tests/exchange.rs` checks Neuradix
against it, and `verify_export.py` checks Neuradix's round trip of each with the official reader.
See [the exchange qualification](../../../../docs/implementation/WP-A06-MCAP-Exchange-Qualification.md).

The generator is the expected-data definition; Rust tests independently assert
all message fields and the schema/metadata contents. Header declarations and
clock labels are retained producer claims, not trusted clock synchronization.
This is container interoperability evidence, not decoded ROS interoperability.

The optional memory files carry 8 or 128 MiB of 64 KiB messages in roughly 1 MiB
LZ4 chunks, without growing indexes. Since M02.09 `--memory` also writes four-channel
representative workloads (`rep-lz4-8mib`, `rep-lz4-128mib`, `rep-raw-128mib`,
`rep-zstd-128mib`, and `rep-lz4-incompressible-32mib`, whose every payload is its
own SHAKE-256 stream), 200,000 tiny messages in one channel (`dense-lz4`), a file
built with `struct` whose one message index fills the importer example's 2 MiB
record cap (`index-at-cap`), a file built with `struct` whose largest record, a
1.8 MB raw chunk, comes last (`late-large-record`, added by the M02.09 late-abort
fix, PR #51), corrupt, truncated and bad-length copies of `rep-lz4-128mib`, and
`expected.json` with each
workload's message count, per-channel counts and digest. `memory.py` measures the
importing child using Linux `/usr/bin/time`, excluding fixture generation. Each
child has a 30-second timeout; the CI wrapper adds an outer timeout. Budgets: 64 MiB
peak RSS for streaming and its refusals, for the archives of `index-at-cap` and
`late-large-record` and for the CLI's other queries; 192 MiB for 128 MiB
materialization; and 96 MiB for the CLI's refusals at the default import limits and
its `record inspect` of `late-large-record`. Streaming growth between workloads must
be at most 12 MiB. Every importer success on a representative workload must
reproduce the generator's digest (the three unchanged M02.08 runs are checked for
exit status and peak only), and every CLI success its record and per-channel counts.
The script then sweeps address-space caps (`RLIMIT_AS`) and, with `--cli NEURADIX`,
measures the CLI's MCAP queries. From each binary's measured floor (the importer's
start-up floor; for the CLI, the floor of `record inspect`, the command swept, which
can need more than `--version`), every sampled cap must end in a correct success or
an explicit out-of-memory refusal; an abort at any cap fails. Before the importer admitted
its late allocations (the M02.09 late-abort fix, PR #51, in review), aborts within 3 MiB of the floor were tolerated,
and `late-large-record` aborted far above it. The sweeps cover these workloads
at the sampled caps, not every file. See the
[A06 evidence](../../../../docs/implementation/WP-A06-Bounded-MCAP-Import.md) and the
[exchange qualification](../../../../docs/implementation/WP-A06-MCAP-Exchange-Qualification.md)
for actual measurements and their limitations.

```sh
cargo build --locked -p neuradix-record --example mcap_import_memory
cargo build --locked -p neuradix-cli
timeout --signal=TERM --kill-after=5s 300s /tmp/a06-fixtures/bin/python -I crates/record/tests/fixtures/memory.py target/debug/examples/mcap_import_memory /tmp/a06-memory --cli target/debug/neuradix
```

Primary producer documentation:
[Python writer API](https://mcap.dev/docs/python/mcap-apidoc/mcap.writer.html),
[Python package release](https://pypi.org/project/mcap/1.3.1/).

## Independent export verification

`mcap_export` produces uncompressed files through the real Neuradix writer and a
File sink. `verify_export.py` uses the separately maintained official Python
`mcap.stream_reader.StreamReader` 1.3.1 to assert every schema, channel, encoding,
metadata entry, payload, sequence and both raw timestamps. It independently checks
record order, footer offsets and data/summary CRC ranges with Python struct/zlib.
It does not use Neuradix import or a Rust writer/reader round-trip for agreement.
The reader is the exact version in the existing requirements; dependencies and
lockfile need no additions. The Rust writer is mcap 0.25.0 (default features off).

Since M02.09 it also round-trips every representative fixture through `mcap_export roundtrip`,
checks that the Zstandard one is refused with no output, and makes the export's sink fail after N
bytes for 440 sampled N: the official reader must reject each of the 438 partial files
below the export's length, the export must report the failed final flush at its full
length, and one N beyond it must succeed. With
`--workloads DIR` it round-trips `rep-lz4-128mib` and compares the official reader's digest with
the generator's; with `--cli NEURADIX` it writes a native recording itself and checks
`neuradix record export` against the documented mapping.

```sh
cargo build --locked -p neuradix-record --example mcap_export
timeout --signal=TERM --kill-after=5s 180s /tmp/a06-fixtures/bin/python -I crates/record/tests/fixtures/verify_export.py target/debug/examples/mcap_export --workloads /tmp/a06-memory --cli target/debug/neuradix
```

Before measurement, writer qualification declares Linux child RSS <=64 MiB for
8/128 MiB payload workloads, <=12 MiB growth, 64 KiB borrowed payloads, fixed
schema/channel definitions, no growing sink buffer and 20-second child deadlines
(120 seconds for the `--workloads` runs, also within 64 MiB). The wrapper adds a 180-second deadline. See [writer evidence](../../../../docs/implementation/WP-A06-Bounded-MCAP-Writer.md)
for results and limitations. Historical-layout Rust tests are compatibility
reconstructions, not independent producer evidence.

Primary independent reader documentation:
[Python StreamReader API](https://mcap.dev/docs/python/mcap-apidoc/mcap.stream_reader.html).
