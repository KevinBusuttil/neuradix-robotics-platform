"""Pinned official Python MCAP 1.3.1 linear reader verifies Neuradix exports.

usage: verify_export.py MCAP_EXPORT [--workloads DIR] [--cli NEURADIX]

MCAP_EXPORT is the `mcap_export` example. Checks, each against data this script
or the independent generator wrote, never against Neuradix's own reading:

- M02.08: the fixed export and the 8/128 MiB writer workloads.
- M02.09: every supported representative fixture is imported and exported
  again through the public streaming API (`roundtrip`). The independent reader
  must find the source's profile, schemas, channels, metadata and every
  message, in order, with valid data and summary CRCs. The unsupported ZSTD
  fixture is refused with no output. The export's sink fails after N bytes
  for 440 sampled N. For each of the 438 below the export's length the
  independent reader must reject the partial file; at N equal to the length
  the bytes are complete but the final flush failed, the export reports the
  failure and the caller must discard the file; one N beyond it succeeds.
- With --workloads (the directory `generate.py --memory` wrote): the 128 MiB
  representative round trip, the output-cap refusal and two failed
  finalisations, each with its peak RSS within 64 MiB. The independent
  reader's digest of the round-tripped file must equal the generator's.
- With --cli: this script writes a native recording itself, `neuradix record
  export` converts it, and the independent reader checks the documented
  mapping. Unrepresentable native input is refused, the destination left
  untouched and no partial file left behind.

Linux memory budgets declared before measurement: each 8/128 MiB workload <=64
MiB child peak RSS; growth <=12 MiB. The same 64 MiB budget applies to every
--workloads run. Producer timeout 20s (120s for --workloads runs).
Every check exits non-zero when it fails, also under `python -O`.
"""
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import zlib

from mcap.stream_reader import StreamReader
from mcap.records import Header, Schema, Channel, Message, Metadata, Statistics, Footer, DataEnd


def require(condition, message):
    """Exit with status 1 unless condition holds; `python -O` cannot remove it."""
    if not condition:
        sys.exit("verify_export.py: check failed: " + message)


def expect(actual, expected, what):
    require(actual == expected, f"{what}: expected {expected!r}, found {actual!r}")


expect(importlib.metadata.version("mcap"), "1.3.1", "mcap version")
require(sys.platform == "linux", "Linux RSS evidence required; unavailable on this OS")
args = sys.argv[1:]
options = {}
for flag in ("--workloads", "--cli"):
    if flag in args:
        i = args.index(flag)
        options[flag] = args[i + 1]
        del args[i:i + 2]
require(len(args) == 1, "usage: verify_export.py MCAP_EXPORT [--workloads DIR] [--cli NEURADIX]")
binary = args[0]
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / "export.mcap"
    subprocess.run([binary, "fixture", str(path)], check=True, timeout=20)
    with path.open("rb") as stream:
        records = list(StreamReader(stream, validate_crcs=True).records)
    header = [r for r in records if isinstance(r, Header)]
    expect(len(header), 1, "header count")
    expect((header[0].profile, header[0].library), ("neuradix-export-evidence", "neuradix-record/0.0.1"), "header")
    schemas = [r for r in records if isinstance(r, Schema)]
    expect([(s.id, s.name, s.encoding, s.data) for s in schemas], [(42, "example/Bytes", "custom/schema", b"\0schema\xff")], "schemas")
    channels = [r for r in records if isinstance(r, Channel)]
    expect([(c.id, c.schema_id, c.topic, c.message_encoding, c.metadata) for c in channels], [
        (7, 42, "sensor/bytes", "opaque/custom", {"clock.source": "device-boot", "clock.log": "host-boot"}),
        (0, 0, "raw", "", {"note": "no inferred epoch"})], "channels")
    messages = [r for r in records if isinstance(r, Message)]
    expect([(m.channel_id, m.sequence, m.log_time, m.publish_time, m.data) for m in messages], [
        (7, 0, 1, 0, b"\0\x01\xff"), (0, 5, 9, 7, b""), (7, 2**32-1, 2**64-1, 2**64-2, b"hello")], "messages")
    metadata = [r for r in records if isinstance(r, Metadata)]
    expect([(m.name, m.metadata) for m in metadata], [("provenance", {"producer": "neuradix", "time": "raw ns"})], "metadata")
    stats = [r for r in records if isinstance(r, Statistics)]
    expect(len(stats), 1, "statistics record count")
    s = stats[0]
    expect((s.message_count, s.schema_count, s.channel_count, s.metadata_count, s.attachment_count, s.chunk_count), (3, 1, 2, 1, 0, 0), "statistics counts")
    expect((s.message_start_time, s.message_end_time, s.channel_message_counts), (1, 2**64-1, {0: 1, 7: 2}),
           "statistics times and channel message counts")
    expect(len(records), 11, f"record count ({[type(r).__name__ for r in records]})")
    # Validate structure/CRC independently of both Neuradix and the Rust vendor.
    data = path.read_bytes()
    pos, frames = 8, []
    while pos < len(data)-8:
        op, size = struct.unpack_from("<BQ", data, pos)
        frames.append((op, pos, pos+9+size))
        pos += 9+size
    expect([op for op, _, _ in frames], [1, 3, 4, 4, 12, 5, 5, 5, 15, 11, 2], "record opcodes")
    footer = next(r for r in records if isinstance(r, Footer))
    data_end = next(r for r in records if isinstance(r, DataEnd))
    expect(footer.summary_start, frames[-2][1], "footer summary start")
    expect(footer.summary_offset_start, 0, "footer summary offset start")
    data_crc = zlib.crc32(data[:frames[-3][1]])
    require(data_crc != 0, "data section CRC is zero")
    expect(data_end.data_section_crc, data_crc, "data section CRC")
    summary_crc = zlib.crc32(data[footer.summary_start:frames[-1][1]+25])
    require(summary_crc != 0, "summary CRC is zero")
    expect(footer.summary_crc, summary_crc, "summary CRC")
    expect(data[:8], b"\x89MCAP0\r\n", "leading magic")
    expect(data[-8:], b"\x89MCAP0\r\n", "trailing magic")
    print("INDEPENDENT_EXPORT_EVIDENCE=mcap-python-1.3.1 exact semantic/structure/CRC agreement")
    results = []
    for mib in [8, 128]:
        rss = Path(directory) / "rss.txt"
        run = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss), binary, str(mib), str(path)],
                             check=True, timeout=20, capture_output=True, text=True)
        peak = int(rss.read_text())
        require(peak <= 64*1024, f"{mib} MiB: peak RSS {peak} KiB exceeds the 64 MiB budget")
        size = path.stat().st_size
        require(size > mib*1024*1024, f"{mib} MiB workload wrote only {size} bytes")
        print(run.stdout.strip())
        results.append({"payload_mib": mib, "messages": mib*16, "peak_rss_kib": peak, "budget_mib": 64})
    require(results[1]["peak_rss_kib"] <= results[0]["peak_rss_kib"] + 12*1024,
            f"peak RSS grew by more than 12 MiB from 8 to 128 MiB: {results}")
    print("MCAP_WRITER_MEMORY_EVIDENCE=" + json.dumps(results, sort_keys=True))


# ---- M02.09: round trip through the independent reader -------------------

FIXTURES = Path(__file__).resolve().parent
EXPECTED = json.loads((FIXTURES / "representative.json").read_text(encoding="utf-8"))


def digest(messages):
    """The generator's message digest: file order, every field and payload."""
    h = hashlib.sha256()
    for channel, sequence, log, publish, data in messages:
        h.update(struct.pack("<HIQQQ", channel, sequence, log, publish, len(data)) + data)
    return h.hexdigest()


def frames_of(data):
    """(opcode, start, end) of every top-level record between the magics."""
    pos, frames = 8, []
    while pos < len(data) - 8:
        op, size = struct.unpack_from("<BQ", data, pos)
        frames.append((op, pos, pos + 9 + size))
        pos += 9 + size
    expect(pos, len(data) - 8, "records end at the trailing magic")
    return frames


def check_structure(data, what):
    """A Neuradix export: unchunked, Statistics-only summary, both CRCs non-zero and right."""
    expect(data[:8], b"\x89MCAP0\r\n", f"{what}: leading magic")
    expect(data[-8:], b"\x89MCAP0\r\n", f"{what}: trailing magic")
    frames = frames_of(data)
    ops = [op for op, _, _ in frames]
    expect(ops[-3:], [15, 11, 2], f"{what}: DataEnd, Statistics, Footer close the file")
    expect(ops.count(6), 0, f"{what}: chunk count")
    data_end, stats, footer = frames[-3:]
    data_crc = zlib.crc32(data[:data_end[1]])
    require(data_crc != 0, f"{what}: data section CRC is zero")
    expect(struct.unpack_from("<I", data, data_end[1] + 9)[0], data_crc, f"{what}: data section CRC")
    summary_start, offset_start, summary_crc = struct.unpack_from("<QQI", data, footer[1] + 9)
    expect((summary_start, offset_start), (stats[1], 0), f"{what}: footer summary start/offsets")
    crc = zlib.crc32(data[summary_start:footer[1] + 25])
    require(crc != 0, f"{what}: summary CRC is zero")
    expect(summary_crc, crc, f"{what}: summary CRC")


def read_all(path):
    """Every record through the independent reader, with its CRC checks on."""
    with open(path, "rb") as stream:
        return list(StreamReader(stream, validate_crcs=True).records)


def rejected(path):
    """The independent reader refuses the file (any exception), or finds no footer."""
    try:
        records = read_all(path)
    except Exception as error:  # noqa: BLE001 -- any refusal is a refusal
        return type(error).__name__
    return None if any(isinstance(r, Footer) for r in records) else "no footer"


def exporter(*argv, timeout=20):
    """Run the example; return (exit status, stdout+stderr, peak RSS KiB)."""
    with tempfile.TemporaryDirectory() as scratch:
        rss = Path(scratch) / "rss.txt"
        done = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss), binary, *argv],
                              timeout=timeout, capture_output=True, text=True)
        lines = rss.read_text().split()
        require("signal" not in lines, f"{argv}: terminated by a signal: {done.stderr[-500:]!r}")
        return done.returncode, done.stdout + done.stderr, int(lines[-1])


def roundtrip_result(output):
    lines = [line for line in output.splitlines() if line.startswith("RESULT ")]
    expect(len(lines), 1, "RESULT lines")
    return json.loads(lines[0][len("RESULT "):])


def check_representative(records, variant):
    """The round-tripped file holds everything the generator wrote, in order."""
    header = [r for r in records if isinstance(r, Header)]
    expect([(h.profile, h.library) for h in header],
           [(EXPECTED["header"]["profile"], "neuradix-record/0.0.1")], f"{variant}: header")
    expect(sorted((s.id, s.name, s.encoding, s.data.hex()) for s in records if isinstance(s, Schema)),
           sorted((s["id"], s["name"], s["encoding"], s["data"]) for s in EXPECTED["schemas"]),
           f"{variant}: schemas")
    expect(sorted((c.id, c.schema_id, c.topic, c.message_encoding, c.metadata)
                  for c in records if isinstance(c, Channel)),
           sorted((c["id"], c["schema_id"], c["topic"], c["message_encoding"], c["metadata"])
                  for c in EXPECTED["channels"]), f"{variant}: channels")
    expect([(m.name, m.metadata) for m in records if isinstance(m, Metadata)],
           [(m["name"], m["entries"]) for m in EXPECTED["metadata"]], f"{variant}: metadata")
    messages = [(m.channel_id, m.sequence, m.log_time, m.publish_time, m.data)
                for m in records if isinstance(m, Message)]
    expect(messages, [(m["channel_id"], m["sequence"], m["log_time"], m["publish_time"],
                       bytes.fromhex(m["data"])) for m in EXPECTED["messages"]],
           f"{variant}: messages in file order")
    expect(digest(messages), EXPECTED["message_digest"], f"{variant}: message digest")
    stats = [r for r in records if isinstance(r, Statistics)]
    expect(len(stats), 1, f"{variant}: statistics records")
    s = stats[0]
    logs = [m[2] for m in messages]
    expect((s.message_count, s.schema_count, s.channel_count, s.metadata_count,
            s.attachment_count, s.chunk_count),
           (len(messages), len(EXPECTED["schemas"]), len(EXPECTED["channels"]),
            len(EXPECTED["metadata"]), 0, 0), f"{variant}: statistics counts")
    expect((s.message_start_time, s.message_end_time), (min(logs), max(logs)),
           f"{variant}: statistics times")
    expect({k: v for k, v in s.channel_message_counts.items() if v},
           {int(k): v for k, v in EXPECTED["channel_message_counts"].items() if v},
           f"{variant}: channel message counts")


exchange = []
with tempfile.TemporaryDirectory() as directory:
    directory = Path(directory)
    supported = [name for name, v in EXPECTED["variants"].items() if v["supported"]]
    expect(sorted(supported), sorted(["representative-unchunked", "representative-raw",
                                      "representative-lz4", "representative-lz4-default-crc",
                                      "representative-lz4-streamed"]), "supported variants")
    outputs = {}
    for variant in sorted(EXPECTED["variants"]):
        source = directory / f"{variant}.mcap"
        source.write_bytes(bytes.fromhex((FIXTURES / f"{variant}.mcap.hex").read_text().strip()))
        out = directory / f"{variant}.out.mcap"
        code, output, peak = exporter("roundtrip", str(source), str(out))
        if variant not in supported:
            require(code != 0, f"{variant}: unsupported input was exported")
            require("only uncompressed and LZ4 are enabled" in output, f"{variant}: {output!r}")
            require(not out.exists(), f"{variant}: a refused round trip left {out.name}")
            exchange.append({"variant": variant, "outcome": "refused, no output", "peak_rss_kib": peak})
            continue
        expect(code, 0, f"{variant}: round trip exit ({output[-500:]!r})")
        result = roundtrip_result(output)
        expect(result["digest"], EXPECTED["message_digest"], f"{variant}: producer's digest")
        data = out.read_bytes()
        expect(result["output_bytes"], len(data), f"{variant}: output bytes")
        check_structure(data, variant)
        check_representative(read_all(out), variant)
        # Records keep the source's data-section order. The four chunked
        # variants give identical bytes; the unchunked one differs because its
        # metadata follows the messages. Content may not differ.
        outputs[variant] = data
        exchange.append({"variant": variant, "outcome": "independent reader agrees",
                         "output_bytes": len(data), "skipped_auxiliary": result["skipped_auxiliary"],
                         "peak_rss_kib": peak})
    print("INDEPENDENT_ROUNDTRIP_EVIDENCE=" + json.dumps(exchange, sort_keys=True))

    # Failed finalisation: a sink that stops after N bytes. Every offset of the
    # head and the finalisation tail, and a stride through the body.
    complete = outputs["representative-lz4"]
    total = len(complete)
    offsets = sorted(set(range(0, 64)) | set(range(64, total - 256, 61)) | set(range(total - 256, total + 2)))
    source = directory / "representative-lz4.mcap"
    partial = directory / "partial.mcap"
    refused = {}
    for n in offsets:
        if partial.exists():
            partial.unlink()
        code, output, _ = exporter("roundtrip-fail-at", str(n), str(source), str(partial))
        if n > total:
            expect(code, 0, f"sink limit {n} beyond the {total}-byte export")
            expect(partial.read_bytes(), complete, f"sink limit {n}: export")
            continue
        require(code != 0, f"sink failing after {n} bytes reported success")
        require(output.startswith("Error: ") and "RESULT" not in output,
                f"sink limit {n}: {output[-300:]!r}")
        data = partial.read_bytes()
        expect(len(data), n, f"sink limit {n}: bytes kept")
        if n == total:
            # Every byte reached the file and only the final flush failed: the
            # export reports failure, and the caller must discard the file.
            expect(data, complete, "complete bytes behind the failed flush")
            continue
        why = rejected(partial)
        require(why is not None, f"the independent reader accepted a {n}-byte partial export")
        refused[why] = refused.get(why, 0) + 1
    print("FAILED_FINALISATION_EVIDENCE=" + json.dumps(
        {"export_bytes": total, "sink_limits": len(offsets), "rejected_partials": refused,
         "complete_bytes_failed_flush": "reported as failure"}, sort_keys=True))


def stream_digest(path):
    """Message digest and per-channel counts of a large file, read once, CRCs on."""
    h, channels, footers = hashlib.sha256(), {}, 0
    with open(path, "rb") as stream:
        for r in StreamReader(stream, validate_crcs=True).records:
            if isinstance(r, Message):
                h.update(struct.pack("<HIQQQ", r.channel_id, r.sequence, r.log_time,
                                     r.publish_time, len(r.data)) + r.data)
                channels[str(r.channel_id)] = channels.get(str(r.channel_id), 0) + 1
            footers += isinstance(r, Footer)
    expect(footers, 1, f"{path.name}: footer")
    return h.hexdigest(), channels


if "--workloads" in options:
    workloads = Path(options["--workloads"])
    generated = json.loads((workloads / "expected.json").read_text())
    want = generated["rep-lz4-128mib"]
    large = []
    with tempfile.TemporaryDirectory() as directory:
        out = Path(directory) / "rep-128mib.out.mcap"
        code, output, peak = exporter("roundtrip", str(workloads / "rep-lz4-128mib.mcap"), str(out),
                                      timeout=120)
        expect(code, 0, f"128 MiB round trip exit ({output[-500:]!r})")
        require(peak <= 64 * 1024, f"128 MiB round trip: peak RSS {peak} KiB exceeds 64 MiB")
        result = roundtrip_result(output)
        expect(result["digest"], want["digest"], "128 MiB round trip: producer's digest")
        size = out.stat().st_size
        expect(result["output_bytes"], size, "128 MiB round trip: output bytes")
        expect(stream_digest(out), (want["digest"], want["channels"]),
               "128 MiB round trip: independent digest and channel counts")
        large.append({"run": "roundtrip rep-lz4-128mib", "outcome": "independent digest agrees",
                      "messages": want["messages"], "output_bytes": size, "peak_rss_kib": peak,
                      "budget_mib": 64})
        out.unlink()
        # A sink failing half way and one failing at the last byte.
        for n in (size // 2, size - 1):
            code, output, peak = exporter("roundtrip-fail-at", str(n),
                                          str(workloads / "rep-lz4-128mib.mcap"), str(out), timeout=120)
            require(code != 0 and "RESULT" not in output, f"sink limit {n}: {output[-300:]!r}")
            require(peak <= 64 * 1024, f"sink limit {n}: peak RSS {peak} KiB exceeds 64 MiB")
            expect(out.stat().st_size, n, f"sink limit {n}: bytes kept")
            why = rejected(out)
            require(why is not None, f"the independent reader accepted a {n}-byte partial export")
            large.append({"run": f"roundtrip-fail-at {n} rep-lz4-128mib",
                          "outcome": f"refused; independent reader: {why}", "peak_rss_kib": peak,
                          "budget_mib": 64})
            out.unlink()
        code, output, peak = exporter("refuse-output", "128", str(out), timeout=120)
        require(code != 0 and 'WriteLimit { kind: "output bytes"' in output,
                f"refuse-output: {output[-300:]!r}")
        require(not out.exists(), "refuse-output left its output")
        require(peak <= 64 * 1024, f"refuse-output: peak RSS {peak} KiB exceeds 64 MiB")
        large.append({"run": "refuse-output 128 MiB into a 16 MiB cap", "outcome": "refused, no output",
                      "peak_rss_kib": peak, "budget_mib": 64})
    print("MCAP_EXCHANGE_MEMORY_EVIDENCE=" + json.dumps(large, sort_keys=True))


# ---- M02.09: the CLI's supported export, from a native file written here ----

def native(manifest, records):
    """The native container as documented in crates/record/src/native.rs."""
    body = json.dumps(manifest).encode()
    out = b"NRXREC\x01" + struct.pack("<I", len(body)) + body
    for channel, sequence, domain, nanos, payload in records:
        out += struct.pack("<HQB", channel, sequence, domain) + nanos.to_bytes(16, "little", signed=True)
        out += struct.pack("<I", len(payload)) + payload
    return out


DOMAINS = {"monotonic": 0, "utc": 1, "sensor": 2, "simulation": 3, "replay": 4}

if "--cli" in options:
    cli = options["--cli"]

    def neuradix(*words):
        done = subprocess.run([cli, "-o", "json", *words], timeout=20, capture_output=True, text=True)
        return done.returncode, json.loads(done.stdout)

    manifest = {
        "formatVersion": 1, "writer": "verify_export.py",
        "channels": [
            {"id": 3, "name": "navigation/depth", "schema_id": "sha256:" + "ab" * 32,
             "clock_domain": "monotonic",
             "wire": {"codec_id": "neuradix.scalar-le.v2", "wire_id": "sha256:" + "cd" * 32}},
            {"id": 0, "name": "raw/bytes", "schema_id": "opaque", "clock_domain": "utc"},
            {"id": 65535, "name": "sim/state", "schema_id": "sim", "clock_domain": "simulation"},
        ],
        "software": [{"name": "verify_export.py", "version": "1"}],
        "seed": 42, "note": "independent native input",
    }
    domain = {c["id"]: DOMAINS[c["clock_domain"]] for c in manifest["channels"]}
    records = [
        (3, 0, 0, b"\x00\x01\xff"), (0, 7, 2**63, b""), (65535, 2**32 - 1, 2**64 - 1, b"state"),
        (3, 1, 0, b"same time"), (0, 6, 5, bytes(range(256))), (3, 2**32 - 2, 1, b"x" * 4096),
    ]
    with tempfile.TemporaryDirectory() as directory:
        directory = Path(directory)
        source = directory / "independent.nrec"
        source.write_bytes(native(manifest, [(c, s, domain[c], t, p) for c, s, t, p in records]))
        out = directory / "export.mcap"
        code, envelope = neuradix("record", "export", str(source), "--out", str(out))
        expect((code, envelope["status"]), (0, "success"), f"record export ({envelope})")
        data = out.read_bytes()
        check_structure(data, "CLI export")
        got = read_all(out)
        expect([(h.profile, h.library) for h in got if isinstance(h, Header)],
               [("neuradix", "neuradix-record/0.0.1")], "CLI export: header")
        meta = [(m.name, m.metadata) for m in got if isinstance(m, Metadata)]
        expect([name for name, _ in meta], ["neuradix.manifest"], "CLI export: metadata names")
        expect(list(meta[0][1]), ["json"], "CLI export: manifest metadata keys")
        expect(json.loads(meta[0][1]["json"]), manifest, "CLI export: manifest")
        expect(sorted((s.id, s.name, s.encoding, s.data) for s in got if isinstance(s, Schema)),
               sorted((i + 1, c["name"], "neuradix/schema-id", c["schema_id"].encode())
                      for i, c in enumerate(manifest["channels"])), "CLI export: schemas")

        def channel_metadata(c):
            m = {"clockDomain": c["clock_domain"], "schemaIdentity": c["schema_id"]}
            if "wire" in c:
                m.update(codecId=c["wire"]["codec_id"], wireId=c["wire"]["wire_id"])
            return m
        expect(sorted((c.id, c.schema_id, c.topic, c.message_encoding, c.metadata)
                      for c in got if isinstance(c, Channel)),
               sorted((c["id"], i + 1, c["name"], "neuradix", channel_metadata(c))
                      for i, c in enumerate(manifest["channels"])), "CLI export: channels")
        expect([(m.channel_id, m.sequence, m.log_time, m.publish_time, m.data)
                for m in got if isinstance(m, Message)],
               [(c, s, t, t, p) for c, s, t, p in records], "CLI export: messages in order")
        _, native_replay = neuradix("replay", "run", str(source))
        _, mcap_replay = neuradix("replay", "run", str(out))
        expect(mcap_replay["data"]["digest"], native_replay["data"]["digest"],
               "replay digest of the native input and of its MCAP export")
        expect(envelope["data"]["digest"], native_replay["data"]["digest"], "export's source digest")
        cli_evidence = [{"run": "record export independent native", "outcome": "independent reader agrees",
                         "records": len(records), "output_bytes": len(data)}]
        # Native input the MCAP profile cannot represent is refused, the
        # destination is left as it was and nothing else is left behind.
        for what, bad, reason in [
            ("sequence above u32", (3, 2**32, 0, b""), "sequence"),
            ("negative time", (3, 0, -1, b""), "timestamp"),
        ]:
            source.write_bytes(native(manifest, [(c, s, domain[c], t, p) for c, s, t, p in records + [bad]]))
            out.write_bytes(b"previous export")
            before = sorted(p.name for p in directory.iterdir())
            code, envelope = neuradix("record", "export", str(source), "--out", str(out))
            expect((code, envelope["status"]), (1, "failure"), f"{what}: record export")
            require(any(reason in e for e in envelope["errors"]), f"{what}: {envelope['errors']}")
            expect(out.read_bytes(), b"previous export", f"{what}: destination")
            expect(sorted(p.name for p in directory.iterdir()), before, f"{what}: files left behind")
            cli_evidence.append({"run": f"record export {what}", "outcome": f"refused: {envelope['errors'][0]}"})
    print("CLI_EXPORT_EVIDENCE=" + json.dumps(cli_evidence, sort_keys=True))
