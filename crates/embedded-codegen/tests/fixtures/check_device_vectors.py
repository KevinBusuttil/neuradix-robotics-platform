#!/usr/bin/env python3
"""Independent check of a `neuradix.device-vectors.v1` set (WP-A03).

Standard library only. It imports and runs no Neuradix code. From the contract
YAML it derives the schema identity under the rules in RFC-0024 section 4,
builds the scalar v2 and v1 wire descriptors of RFC-0024 section 5, and hashes
them. From the vector file it re-derives every vector's bytes with `struct` and
checks that every malformed case shows exactly its declared cause. It prints one
`NRXV_INDEPENDENT_CHECK=` JSON line and exits 1 on any disagreement.

Before any of that it reproduces the RFC's worked `vehicle-depth@1.0.0`
schema ID and wire ID, so the hashing rules here are tied to the RFC text and
not to the generator.

The YAML reader is deliberately narrow. It accepts only the flat, ASCII-only
layout of `tiny-telemetry.yaml` (one-line field maps, a maximum age in s, ms,
us or ns) and refuses any line it does not recognise. Non-ASCII text is refused
because RFC-0024 does not yet pin the identity's JSON escaping (its Q2).

The set file must be a JSON object with exactly the format's keys, no repeated
key, at least one vector, and case names that are unique and match
`[a-z0-9][a-z0-9-]*`, at most 48 characters.

Usage: python3 -I check_device_vectors.py <set.vectors.json> <contract.yaml>
"""

import hashlib
import json
import re
import struct
import sys

SET_FORMAT = "neuradix.device-vectors.v1"
CODEC_V2 = "neuradix.scalar-le.v2"
CODEC_V1 = "neuradix.scalar-le.v1"
SIZES = {"bool": 1, "int32": 4, "uint32": 4, "float32": 4, "int64": 8, "uint64": 8}
PACK = {"int32": "<i", "uint32": "<I", "int64": "<q", "uint64": "<Q"}
NANOS = {"s": 1_000_000_000, "ms": 1_000_000, "us": 1_000, "ns": 1}

# RFC-0024 section 4 and section 5, worked example for vehicle-depth@1.0.0.
RFC_EXAMPLE = {
    "identity": {
        "apiVersion": "contracts.neuradix.io/v1alpha1",
        "kind": "StreamContract",
        "metadata": {
            "name": "vehicle-depth",
            "namespace": "io.neuradix.navigation",
            "version": "1.0.0",
        },
        "payload": {
            "fields": [
                {"name": "depth", "type": "float64", "unit": "m"},
                {"name": "uncertainty", "type": "float64", "unit": "m"},
            ]
        },
        "semantics": {
            "authoritativeTimestamp": "measurement",
            "clockDomain": "monotonic",
            "frame": "vehicle/base",
            "maximumAgeNanos": "100000000",
        },
    },
    "layout": [("depth", "float64", 8), ("uncertainty", "float64", 8)],
    "schema_id": "sha256:4c9c5d9381658f7779ef0d3ef11eda3f29006f7e751d06dba40a12d6f4ce2a73",
    "wire_id": "sha256:4780f56bd7e4780987152907da8156c19dd2946470bc550c35abb16285d7b11d",
}


class Refused(Exception):
    pass


def sha256(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def schema_id(identity):
    preimage = json.dumps(identity, sort_keys=True, separators=(",", ":"))
    return sha256(preimage.encode("ascii"))


def wire_id(codec, schema, layout):
    """RFC-0024 section 5: a compact descriptor in this exact key order."""
    fields, offset = [], 0
    for name, ty, size in layout:
        fields.append(
            '{"name":"%s","ty":"%s","offset":%d,"size":%d}' % (name, ty, offset, size)
        )
        offset += size
    descriptor = '{"codec_id":"%s","schema_id":"%s","wire_len":%d,"fields":[%s]}' % (
        codec,
        schema,
        offset,
        ",".join(fields),
    )
    return sha256(descriptor.encode("ascii")), offset


def read_contract(text):
    """Read the flat contract YAML into its identity document and field list."""
    scalars = {
        "apiVersion": r"apiVersion: (\S+)",
        "kind": r"kind: (\S+)",
        "namespace": r"  namespace: (\S+)",
        "name": r"  name: (\S+)",
        "version": r"  version: (\S+)",
        "frame": r"    frame: (\S+)",
        "clockDomain": r"    clockDomain: (\S+)",
        "authoritativeTimestamp": r"    authoritativeTimestamp: (\S+)",
        "maximumAge": r"    maximumAge: ([0-9]+)(s|ms|us|ns)",
    }
    ignored = [
        r"metadata:",
        r"spec:",
        r"  description: .*",
        r"  payload:",
        r"    type: object",
        r"    fields:",
        r"  semantics:",
        r"  delivery:",
        r"    capacity: [0-9]+",
        r"    overflow: \S+",
    ]
    field_line = r"      ([a-z][a-z0-9_]*): \{ type: ([a-z0-9]+)(?:, unit: ([^ ,{}]+))? \}"
    found, fields = {}, []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.isascii():
            raise Refused(f"contract line {number} is not ASCII, outside this narrow reader")
        if not line.strip():
            continue
        match = re.fullmatch(field_line, line)
        if match:
            fields.append(match.groups())
            continue
        for key, pattern in scalars.items():
            match = re.fullmatch(pattern, line)
            if match:
                if key in found:
                    raise Refused(f"contract line {number}: `{key}` repeated")
                found[key] = match.groups()
                break
        else:
            if not any(re.fullmatch(pattern, line) for pattern in ignored):
                raise Refused(f"contract line {number} is outside this narrow reader: {line!r}")
    missing = [key for key in scalars if key not in found]
    if missing or not fields:
        raise Refused(f"contract lacks {missing or 'fields'}")
    names = [name for name, _, _ in fields]
    if len(set(names)) != len(names):
        raise Refused("contract repeats a field name")
    value, unit = found["maximumAge"]
    identity = {
        "apiVersion": found["apiVersion"][0],
        "kind": found["kind"][0],
        "metadata": {
            "name": found["name"][0],
            "namespace": found["namespace"][0],
            "version": found["version"][0],
        },
        "payload": {
            "fields": [
                dict(
                    {"name": name, "type": ty},
                    **({"unit": unit} if unit is not None else {}),
                )
                for name, ty, unit in sorted(fields)
            ]
        },
        "semantics": {
            "authoritativeTimestamp": found["authoritativeTimestamp"][0],
            "clockDomain": found["clockDomain"][0],
            "frame": found["frame"][0],
            "maximumAgeNanos": str(int(value) * NANOS[unit]),
        },
    }
    layout = []
    for name, ty, _ in sorted(fields):
        if ty not in SIZES:
            raise Refused(f"field `{name}` has type {ty}, which has no device vectors")
        layout.append((name, ty, SIZES[ty]))
    contract = "{}/{}@{}".format(
        found["namespace"][0], found["name"][0], found["version"][0]
    )
    return identity, layout, contract


def groups(text, what):
    parts = text.split(" ") if text else []
    for part in parts:
        if not re.fullmatch(r"(?:[0-9a-f]{2})+", part):
            raise Refused(f"{what}: `{part}` is not lowercase hex octets")
    return [bytes.fromhex(part) for part in parts]


def encode_value(ty, text, what):
    if ty == "bool":
        if text not in ("true", "false"):
            raise Refused(f"{what}: bool `{text}`")
        return bytes([text == "true"])
    if ty == "float32":
        if not re.fullmatch(r"0x[0-9a-f]{8}", text):
            raise Refused(f"{what}: float32 bits `{text}`")
        return struct.pack("<I", int(text, 16))
    if not re.fullmatch(r"-?(?:0|[1-9][0-9]*)", text) or text == "-0":
        raise Refused(f"{what}: {ty} `{text}` is not canonical decimal")
    try:
        return struct.pack(PACK[ty], int(text))
    except struct.error as error:
        raise Refused(f"{what}: {ty} `{text}`: {error}") from None


SET_KEYS = {
    "format", "description", "contract", "codec_id", "wire_id", "wire_len",
    "layout", "vectors", "malformed",
}
VECTOR_KEYS = {"name", "values", "bytes"}
MALFORMED_KEYS = {"name", "cause", "peer_wire_id", "bytes"}
CASE_NAME = r"[a-z0-9][a-z0-9-]{0,47}"


def no_repeated_keys(pairs):
    keys = [key for key, _ in pairs]
    repeated = sorted({key for key in keys if keys.count(key) > 1})
    if repeated:
        raise Refused(f"repeated JSON key {repeated}")
    return dict(pairs)


def exact_keys(entry, keys, what):
    if not isinstance(entry, dict) or set(entry) != keys:
        found = sorted(entry) if isinstance(entry, dict) else type(entry).__name__
        raise Refused(f"{what} must have exactly the keys {sorted(keys)}, found {found}")


def check(set_path, contract_path):
    with open(set_path, "rb") as handle:
        raw = handle.read()
    with open(contract_path, encoding="utf-8") as handle:
        contract_text = handle.read()

    rfc_schema = schema_id(RFC_EXAMPLE["identity"])
    rfc_wire, _ = wire_id(CODEC_V2, rfc_schema, RFC_EXAMPLE["layout"])
    if (rfc_schema, rfc_wire) != (RFC_EXAMPLE["schema_id"], RFC_EXAMPLE["wire_id"]):
        raise Refused(f"RFC-0024 worked example not reproduced: {rfc_schema} {rfc_wire}")

    identity, layout, contract = read_contract(contract_text)
    schema = schema_id(identity)
    wire_v2, wire_len = wire_id(CODEC_V2, schema, layout)
    wire_v1, _ = wire_id(CODEC_V1, schema, layout)

    data = json.loads(raw, object_pairs_hook=no_repeated_keys)
    exact_keys(data, SET_KEYS, "the set")
    if not data["vectors"]:
        raise Refused("a set needs at least one vector")
    names = []
    for vector in data["vectors"]:
        exact_keys(vector, VECTOR_KEYS, "a vector")
        names.append(vector["name"])
    for case in data["malformed"]:
        exact_keys(case, MALFORMED_KEYS, "a malformed case")
        names.append(case["name"])
    for name in names:
        if not isinstance(name, str) or not re.fullmatch(CASE_NAME, name):
            raise Refused(f"case name {name!r} does not match {CASE_NAME}")
    if len(set(names)) != len(names):
        raise Refused("case names are not unique")
    expect = {
        "format": SET_FORMAT,
        "contract": contract,
        "codec_id": CODEC_V2,
        "wire_id": wire_v2,
        "wire_len": wire_len,
    }
    for key, value in expect.items():
        if data.get(key) != value:
            raise Refused(f"set `{key}` is {data.get(key)!r}, derived {value!r}")
    offsets = []
    offset = 0
    for name, ty, size in layout:
        offsets.append({"name": name, "type": ty, "offset": offset, "size": size})
        offset += size
    if data["layout"] != offsets:
        raise Refused(f"set layout {data['layout']} differs from derived {offsets}")

    for vector in data["vectors"]:
        what = vector["name"]
        values, written = vector["values"], groups(vector["bytes"], what)
        if len(values) != len(layout) or len(written) != len(layout):
            raise Refused(f"`{what}` needs one value and one byte group per field")
        for (name, ty, _), value, group in zip(layout, values, written):
            derived = encode_value(ty, value, f"`{what}`.{name}")
            if derived != group:
                raise Refused(
                    f"`{what}`.{name}: {value} packs as {derived.hex()}, file says {group.hex()}"
                )

    bool_offsets = [entry["offset"] for entry in offsets if entry["type"] == "bool"]
    causes = {}
    for case in data["malformed"]:
        what = case["name"]
        payload = b"".join(groups(case["bytes"], what))
        shown = []
        if any(at < len(payload) and payload[at] > 1 for at in bool_offsets):
            shown.append("bool-range")
        if len(payload) != wire_len:
            shown.append("length")
        if case["peer_wire_id"] != wire_v2:
            shown.append("peer")
        if shown != [case["cause"]]:
            raise Refused(f"`{what}` declares {case['cause']} but shows {shown}")
        causes.setdefault(case["cause"], []).append(case)
    needed = ["length", "peer"] + (["bool-range"] if bool_offsets else [])
    for cause in needed:
        if cause not in causes:
            raise Refused(f"no malformed case with cause `{cause}`")
    peers = {case["peer_wire_id"] for case in causes.get("peer", [])}
    for required, label in [(schema, "schema ID"), (wire_v1, "scalar-v1 wire ID")]:
        if required not in peers:
            raise Refused(f"no peer case offers the {label} {required}")

    return {
        "set_digest": sha256(raw),
        "contract": contract,
        "schema_id": schema,
        "wire_id": wire_v2,
        "wire_id_scalar_v1": wire_v1,
        "wire_len": wire_len,
        "vectors": len(data["vectors"]),
        "malformed": {cause: len(cases) for cause, cases in sorted(causes.items())},
        "rfc_0024_example": "reproduced",
        "python": sys.version.split()[0],
    }


def main(argv):
    if len(argv) != 3:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    try:
        result = check(argv[1], argv[2])
    except Exception as error:  # every failure ends in the documented line
        print(f"NRXV_INDEPENDENT_CHECK failed: {error!r}", file=sys.stderr)
        return 1
    print("NRXV_INDEPENDENT_CHECK=" + json.dumps(result, sort_keys=True, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
