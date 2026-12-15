"""Pinned official Python MCAP 1.3.1 linear reader verifies Neuradix exports.

Linux memory budgets declared before measurement: each 8/128 MiB workload <=64
MiB child peak RSS; growth <=12 MiB. Producer timeout 20s, whole CI step 90s.
Every check exits non-zero when it fails, also under `python -O`.
"""
import importlib.metadata
import json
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
binary = sys.argv[1]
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
