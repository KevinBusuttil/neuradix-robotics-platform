"""Independent fixtures: official Python MCAP writer, never Neuradix code.

Run with the adjacent pinned requirements. --check compares committed hex
byte-for-byte; --memory DIR also creates regular-file workloads for RSS tests
and writes DIR/expected.json with their independently computed contents.
Every check exits non-zero when it fails, also under `python -O`.
"""
import argparse
import hashlib
import importlib.metadata
import io
import json
from pathlib import Path
import struct
import sys
import zlib

from mcap.records import Chunk
from mcap.stream_reader import StreamReader
from mcap.writer import CompressionType, IndexType, Writer

PINNED = {"mcap": "1.3.1", "lz4": "4.4.4", "zstandard": "0.23.0"}


def require(condition, message):
    """Exit with status 1 unless condition holds; `python -O` cannot remove it."""
    if not condition:
        sys.exit("generate.py: check failed: " + message)


def fixture(chunked, compression, attachment=False):
    output = io.BytesIO()
    writer = Writer(output, use_chunking=chunked, compression=compression,
                    chunk_size=256, enable_data_crcs=True)
    writer.start(profile="independent-fixture")
    schema = writer.register_schema("example/Bytes", "custom/schema", b"\x00schema\xff")
    first = writer.register_channel("sensor/bytes", "opaque/custom", schema,
                                    {"clock.source": "device-boot", "clock.log": "host-boot"})
    second = writer.register_channel("raw", "", 0, {"note": "no inferred epoch"})
    for channel, sequence, log, publish, data in [
        (first, 0, 1, 0, b"\x00\x01\xff"),
        (second, 0, 9, 7, b""),
        (first, 4294967295, 18446744073709551615, 18446744073709551614, b"hello")]:
        writer.add_message(channel, log, data, publish, sequence)
    writer.add_metadata("provenance", {"fixture": "python-mcap", "time": "raw ns"})
    if attachment:
        writer.add_attachment(1, 2, "unsupported", "text/plain", b"attachment")
    writer.finish()
    return output.getvalue()


U32, U64 = 2**32 - 1, 2**64 - 1
# Representative exchange data. Schema languages and message encodings are
# opaque to Neuradix; "x-vendor/..." stand for encodings nobody can decode.
SCHEMAS = [
    ("geometry_msgs/msg/Point", "ros2msg", b"float64 x\nfloat64 y\nfloat64 z\n"),
    ("neuradix.test.Pose", "protobuf", b"\x0a\x00\xff\x12descriptor\x00"),
    ("Reading", "jsonschema", b'{"type":"object","properties":{"v":{"type":"number"}}}'),
    ("Imu", "flatbuffer", bytes(range(0, 256, 7))),
    ("vendor/Blob", "x-vendor/unknown", b"\x00\x01\x02unknown\xff"),
]
# (topic, message encoding, schema index or None for schemaless, metadata)
CHANNELS = [
    ("/point", "cdr", 0, {"clock.source": "device-boot", "clock.log": "host-boot"}),
    ("/point/filtered", "cdr", 0, {"note": "shares a schema"}),
    ("/pose", "protobuf", 1, {}),
    ("/reading", "json", 2, {"unit": "\u00b0C", "\u043a\u043b\u044e\u0447": "\u0437\u043d\u0430\u0447\u0435\u043d\u0438\u0435"}),
    ("/imu", "flatbuffer", 3, {"clock.source": "imu-hardware"}),
    ("/blob", "x-vendor/opaque", 4, {"vendor": "unknown encoding kept opaque"}),
    ("/log", "json", None, {}),
    ("/empty", "cbor", None, {"declared": "no messages"}),
]
METADATA = [
    ("provenance", {"fixture": "representative", "time": "raw ns"}),
    ("empty", {}),
    ("calibration", {"gain": "1.5", "\u043a\u043b\u044e\u0447": "\u0437\u043d\u0430\u0447\u0435\u043d\u0438\u0435"}),
]
# Streaming producers often write no summary at all: no Statistics, indexes,
# repeated definitions or summary offsets, and no data-section CRC.
STREAMED = {"use_statistics": False, "index_types": IndexType.NONE, "repeat_channels": False,
            "repeat_schemas": False, "use_summary_offsets": False}
# name, chunked, compression, data-section CRC, supported, other writer options.
REPRESENTATIVE = [
    ("representative-unchunked", False, CompressionType.NONE, True, True, {}),
    ("representative-raw", True, CompressionType.NONE, True, True, {}),
    ("representative-lz4", True, CompressionType.LZ4, True, True, {}),
    # The official writer's CRC default: chunk and summary CRCs, no data-section CRC.
    ("representative-lz4-default-crc", True, CompressionType.LZ4, False, True, {}),
    ("representative-lz4-streamed", True, CompressionType.LZ4, False, True, STREAMED),
    # The official writer's default compression, which Neuradix refuses.
    ("representative-zstd", True, CompressionType.ZSTD, True, False, {}),
]


def representative_messages():
    """60 interleaved messages: (channel index, sequence, log, publish, data)."""
    sequences = [0, 10, 100, 0, U32 - 2, 5, 7]
    out = []
    for i in range(60):
        channel = [0, 1, 2, 3, 4, 5, 6, 0, 4, 2][i % 10] if i % 13 else 4
        size = 1500 if i == 31 else [0, 1, 3, 17, 64, 255, 9][i % 7]  # 1500 > chunk size
        data = bytes((i * 37 + k) % 256 for k in range(size))
        log = 1_000_000 + 1_000 * i
        publish = log + [0, -3, 5][i % 3]  # publishing equal to, before and after logging
        if i == 20:
            log = 999_000  # file order is not log-time order
        if i == 40:
            log, publish = 0, U64
        if i == 41:
            log, publish = U64, 0
        if channel == 6:
            sequence = 7  # a repeated sequence
        else:
            sequence = sequences[channel]  # /imu wraps past u32::MAX to 0
            sequences[channel] = (sequences[channel] + 1) % (U32 + 1)
        out.append((channel, sequence, log, publish, data))
    return out


def message_digest(messages):
    """SHA-256 over every message in file order: <HIQQQ> fields, then the data."""
    digest = hashlib.sha256()
    for channel, sequence, log, publish, data in messages:
        digest.update(struct.pack("<HIQQQ", channel, sequence, log, publish, len(data)))
        digest.update(data)
    return digest.hexdigest()


def representative(chunked, compression, data_crcs, options=None):
    output = io.BytesIO()
    writer = Writer(output, use_chunking=chunked, compression=compression, chunk_size=1024,
                    enable_data_crcs=data_crcs, **(options or {}))
    writer.start()
    schema_ids = [writer.register_schema(*schema) for schema in SCHEMAS]
    # Register every channel before the first message: the pinned writer drops
    # definitions left in a chunk that never receives a message.
    channel_ids = [writer.register_channel(topic, encoding, 0 if schema is None else schema_ids[schema],
                                           metadata)
                   for topic, encoding, schema, metadata in CHANNELS]
    for channel, sequence, log, publish, data in representative_messages():
        writer.add_message(channel_ids[channel], log, data, publish, sequence)
    for name, entries in METADATA:
        writer.add_metadata(name, entries)
    writer.finish()
    return output.getvalue(), schema_ids, channel_ids


def representative_expected(variants):
    """Expected data, defined here and asserted independently by the Rust tests."""
    _, schema_ids, channel_ids = representative(False, CompressionType.NONE, True)
    messages = [(channel_ids[c], s, log, publish, data)
                for c, s, log, publish, data in representative_messages()]
    counts = {str(channel_ids[c]): 0 for c in range(len(CHANNELS))}
    for channel, *_ in messages:
        counts[str(channel)] += 1
    return {
        "header": {"profile": "", "library": "python mcap 1.3.1"},
        "schemas": [{"id": i, "name": n, "encoding": e, "data": d.hex()}
                    for i, (n, e, d) in zip(schema_ids, SCHEMAS)],
        "channels": [{"id": i, "schema_id": 0 if s is None else schema_ids[s], "topic": t,
                      "message_encoding": e, "metadata": m}
                     for i, (t, e, s, m) in zip(channel_ids, CHANNELS)],
        "metadata": [{"name": n, "entries": e} for n, e in METADATA],
        "messages": [{"channel_id": c, "sequence": s, "log_time": log, "publish_time": publish,
                      "data": data.hex()} for c, s, log, publish, data in messages],
        "channel_message_counts": counts,
        "message_digest": message_digest(messages),
        "variants": variants,
    }


def chunk_count(data):
    return sum(isinstance(r, Chunk) for r in StreamReader(io.BytesIO(data), emit_chunks=True).records)


def memory_fixture(path, mib):
    # Bounded producer buffering too; no full workload retained in Python.
    with path.open("wb") as output:
        writer = Writer(output, compression=CompressionType.LZ4, chunk_size=1 << 20,
                        index_types=IndexType.NONE, repeat_channels=False,
                        repeat_schemas=False, use_summary_offsets=False,
                        enable_data_crcs=True)
        writer.start(profile="rss-workload")
        channel = writer.register_channel("memory", "opaque", 0)
        payload = bytes(range(256)) * 256
        for i in range(mib * 16):
            writer.add_message(channel, i, payload, i, i)
        writer.finish()


# Representative memory workloads: four channels with different encodings and
# payload sizes, repeated in groups. A 64 KiB payload repeats one 4 KiB block,
# like raw imagery; the others are slices of one 8 KiB block. Repeated across
# messages, those slices compress too: the 128 MiB LZ4 and Zstandard workloads
# are about 30 and 68 times smaller than their payload. The incompressible
# workload gives every message its own SHAKE-256 stream instead.
MEMORY_CHANNELS = [  # topic, encoding, schema index or None, payload bytes, per group
    ("/camera", "cdr", 0, 65536, 1),
    ("/lidar", "protobuf", 1, 4096, 4),
    ("/imu", "flatbuffer", 3, 256, 16),
    ("/log", "json", None, 16, 4),
]
GROUP_BYTES = sum(size * count for *_, size, count in MEMORY_CHANNELS)


def random_block(size):
    out = bytearray()
    seed = b"neuradix-m0209"
    while len(out) < size:
        seed = hashlib.sha256(seed).digest()
        out += seed
    return bytes(out[:size])


BLOCK = random_block(8192)


def memory_messages(mib, incompressible=False):
    """Yield (channel index, sequence, log, publish, data) for `mib` MiB of payload."""
    groups = (mib << 20) // GROUP_BYTES
    sequence = 0
    for group in range(groups):
        for channel, (_, _, _, size, count) in enumerate(MEMORY_CHANNELS):
            for k in range(count):
                offset = (group * 61 + channel * 17 + k * 7) % 4096
                if incompressible:
                    data = hashlib.shake_256(struct.pack("<Q", sequence)).digest(size)
                elif size >= 4096 * 2:
                    data = BLOCK[offset:offset + 4096] * (size // 4096)
                else:
                    data = BLOCK[offset:offset + size]
                log = 1_000_000 + group * 10_000_000 + channel * 1_000 + k
                yield channel, sequence & U32, log, log - 250, data
                sequence += 1


def representative_memory(path, mib, compression, chunked=True, incompressible=False):
    """A representative workload; returns its independently computed contents."""
    digest = hashlib.sha256()
    counts = {}
    messages = 0
    with path.open("wb") as output:
        writer = Writer(output, compression=compression, chunk_size=1 << 20,
                        use_chunking=chunked, enable_data_crcs=True)
        writer.start(profile="representative-memory")
        schemas = [writer.register_schema(*schema) for schema in SCHEMAS]
        channels = [writer.register_channel(topic, encoding,
                                            0 if schema is None else schemas[schema],
                                            {"clock.source": "device-boot"})
                    for topic, encoding, schema, *_ in MEMORY_CHANNELS]
        for channel, sequence, log, publish, data in memory_messages(mib, incompressible):
            writer.add_message(channels[channel], log, data, publish, sequence)
            digest.update(struct.pack("<HIQQQ", channels[channel], sequence, log, publish,
                                      len(data)))
            digest.update(data)
            counts[str(channels[channel])] = counts.get(str(channels[channel]), 0) + 1
            messages += 1
        writer.add_metadata("workload", {"payload_mib": str(mib)})
        writer.finish()
    return {"messages": messages, "channels": counts, "digest": digest.hexdigest(),
            "bytes": path.stat().st_size, "payload_mib": mib,
            "compression": compression.name.lower(), "chunked": chunked,
            "incompressible": incompressible}


def dense_memory(path, count):
    """Many tiny messages on one channel: message indexes of tens of thousands of entries."""
    digest = hashlib.sha256()
    with path.open("wb") as output:
        writer = Writer(output, compression=CompressionType.LZ4, chunk_size=1 << 20,
                        enable_data_crcs=True)
        writer.start(profile="dense-memory")
        channel = writer.register_channel("/dense", "json", 0)
        for i in range(count):
            data = BLOCK[i % 4096:i % 4096 + 16]
            writer.add_message(channel, i, data, i, i & U32)
            digest.update(struct.pack("<HIQQQ", channel, i & U32, i, i, len(data)))
            digest.update(data)
        writer.finish()
    return {"messages": count, "channels": {str(channel): count}, "digest": digest.hexdigest(),
            "bytes": path.stat().st_size, "payload_mib": count * 16 / (1 << 20),
            "compression": "lz4", "chunked": True}


def index_at_cap(path, record_cap):
    """1,024 messages and one message index that fills the record cap, built with struct.

    The index is retained as opaque wire bytes; a reader that expands it into
    entries holds a second copy as large as the record.
    """
    def record(op, body):
        return struct.pack("<BQ", op, len(body)) + body

    def string(text):
        return struct.pack("<I", len(text)) + text

    digest = hashlib.sha256()
    out = [b"\x89MCAP0\r\n", record(1, string(b"index-at-cap") + string(b"generate.py")),
           record(4, struct.pack("<HH", 1, 0) + string(b"/indexed") + string(b"opaque")
                  + struct.pack("<I", 0))]
    count = 1024
    for i in range(count):
        data = BLOCK[i % 4096:i % 4096 + 64]
        out.append(record(5, struct.pack("<HIQQ", 1, i, i, i + 7) + data))
        digest.update(struct.pack("<HIQQQ", 1, i, i, i + 7, len(data)))
        digest.update(data)
    entries = (record_cap - 6) // 16
    out.append(record(7, struct.pack("<HI", 1, 16 * entries)
                      + b"".join(struct.pack("<QQ", i, 8 * i) for i in range(entries))))
    require(len(out[-1]) - 9 > record_cap - 16, "the index fills the record cap")
    out += [record(0x0F, struct.pack("<I", 0)), record(2, bytes(20)), b"\x89MCAP0\r\n"]
    path.write_bytes(b"".join(out))
    return {"messages": count, "channels": {"1": count}, "digest": digest.hexdigest(),
            "bytes": path.stat().st_size, "payload_mib": count * 64 / (1 << 20),
            "compression": "none", "chunked": False}


def late_large_record(path, early=400, late=30, size=60_000):
    """Raw chunks of two messages, then one chunk of `late` messages, built with struct.

    The last chunk (about 1.8 MB) is larger than any record before it, so a
    reader whose buffer grows to the largest record so far must grow once
    more at the end, after an archive has filled memory with everything else.
    """
    def record(op, body):
        return struct.pack("<BQ", op, len(body)) + body

    def string(text):
        return struct.pack("<I", len(text)) + text

    def chunk(first, count):
        inner, digest_parts = [], []
        for i in range(first, first + count):
            data = bytes([i % 251]) * size
            inner.append(record(5, struct.pack("<HIQQ", 1, i, i, i + 7) + data))
            digest_parts.append(struct.pack("<HIQQQ", 1, i, i, i + 7, size) + data)
        plain = b"".join(inner)
        body = (struct.pack("<QQQI", first, first + count - 1, len(plain), zlib.crc32(plain))
                + string(b"") + struct.pack("<Q", len(plain)) + plain)
        return record(6, body), digest_parts

    digest = hashlib.sha256()
    out = [b"\x89MCAP0\r\n", record(1, string(b"late-large-record") + string(b"generate.py")),
           record(4, struct.pack("<HH", 1, 0) + string(b"/late") + string(b"opaque")
                  + struct.pack("<I", 0))]
    sizes = []
    for first, count in [(i, 2) for i in range(0, early, 2)] + [(early, late)]:
        data, parts = chunk(first, count)
        out.append(data)
        sizes.append(len(data))
        for part in parts:
            digest.update(part)
    require(sizes[-1] > 10 * max(sizes[:-1]), "the last chunk is the largest record by far")
    out += [record(0x0F, struct.pack("<I", 0)), record(2, bytes(20)), b"\x89MCAP0\r\n"]
    path.write_bytes(b"".join(out))
    count = early + late
    return {"messages": count, "channels": {"1": count}, "digest": digest.hexdigest(),
            "bytes": path.stat().st_size, "payload_mib": count * size / (1 << 20),
            "compression": "none", "chunked": True, "largest_record": sizes[-1] - 9}


def records_of(data):
    """Outer (opcode, start, end) ranges, parsed with struct only."""
    pos, out = 8, []
    while pos < len(data) - 8:
        op, size = struct.unpack_from("<BQ", data, pos)
        out.append((op, pos, pos + 9 + size))
        pos += 9 + size
    return out


def refusal_workloads(directory, source):
    """Damaged copies of an independent workload, each refused at its end."""
    data = source.read_bytes()
    records = records_of(data)
    last_chunk = [r for r in records if r[0] == 6][-1]
    corrupt = bytearray(data)
    corrupt[last_chunk[2] - 100] ^= 0xFF  # inside the last chunk's stored records
    data_end = next(r for r in records if r[0] == 0x0F)
    badlength = bytearray(data)
    badlength[data_end[1] + 1:data_end[1] + 9] = struct.pack("<Q", 1 << 62)
    outputs = {"corrupt": bytes(corrupt), "truncated": data[:-512], "badlength": bytes(badlength)}
    for name, value in outputs.items():
        (directory / f"{source.stem}-{name}.mcap").write_bytes(value)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--memory", type=Path)
    args = parser.parse_args()
    versions = {name: importlib.metadata.version(name) for name in PINNED}
    require(versions == PINNED, f"pinned versions {PINNED}, installed {versions}")
    outputs = {}
    variants = {}
    for name, chunked, compression, data_crcs, supported, options in REPRESENTATIVE:
        data, _, _ = representative(chunked, compression, data_crcs, options)
        outputs[name + ".mcap.hex"] = data.hex() + "\n"
        variants[name] = {"bytes": len(data), "chunks": chunk_count(data),
                          "compression": compression.name.lower(), "data_crc": data_crcs,
                          "summary": not options, "supported": supported}
    outputs["representative.json"] = json.dumps(representative_expected(variants), indent=1,
                                                sort_keys=True, ensure_ascii=False) + "\n"
    for name, chunked, compression, attachment in [
        ("uncompressed", False, CompressionType.NONE, False),
        ("chunked", True, CompressionType.NONE, False),
        ("lz4", True, CompressionType.LZ4, False),
        ("zstd-unsupported", True, CompressionType.ZSTD, False),
        ("attachment-unsupported", False, CompressionType.NONE, True)]:
        data = fixture(chunked, compression, attachment)
        outputs[name + ".mcap.hex"] = data.hex() + "\n"
    provenance = {"producer": "official Python mcap.writer.Writer", "versions": versions,
                  "sha256": {name: hashlib.sha256(bytes.fromhex(value)).hexdigest()
                             for name, value in outputs.items() if name.endswith(".hex")}}
    outputs["provenance.json"] = json.dumps(provenance, indent=2, sort_keys=True) + "\n"
    root = Path(__file__).parent
    for name, text in outputs.items():
        if args.check:
            require((root / name).read_text() == text,
                    f"{name} differs from the regenerated output")
        else:
            (root / name).write_text(text)
    print(json.dumps(provenance, sort_keys=True))
    if args.memory:
        args.memory.mkdir(parents=True, exist_ok=True)
        for size in (8, 128):
            memory_fixture(args.memory / f"{size}mib.mcap", size)
        expected = {}
        for name, mib, compression in [("rep-lz4-8mib", 8, CompressionType.LZ4),
                                       ("rep-lz4-128mib", 128, CompressionType.LZ4),
                                       ("rep-raw-128mib", 128, CompressionType.NONE),
                                       ("rep-zstd-128mib", 128, CompressionType.ZSTD)]:
            expected[name] = representative_memory(args.memory / f"{name}.mcap", mib, compression)
        expected["rep-lz4-incompressible-32mib"] = representative_memory(
            args.memory / "rep-lz4-incompressible-32mib.mcap", 32, CompressionType.LZ4,
            incompressible=True)
        expected["dense-lz4"] = dense_memory(args.memory / "dense-lz4.mcap", 200_000)
        # The importer example's record cap is 2 MiB.
        expected["index-at-cap"] = index_at_cap(args.memory / "index-at-cap.mcap", 2 << 20)
        expected["late-large-record"] = late_large_record(args.memory / "late-large-record.mcap")
        refusal_workloads(args.memory, args.memory / "rep-lz4-128mib.mcap")
        (args.memory / "expected.json").write_text(json.dumps(expected, indent=1, sort_keys=True))


if __name__ == "__main__":
    main()
