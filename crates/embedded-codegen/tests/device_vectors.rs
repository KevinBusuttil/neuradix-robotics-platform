//! Independent device vectors (WP-A03): hand-written bytes, generated
//! projections run on the host, and the fail-closed NRXV1 transcript checker.
//! The AVR compile and the bare-metal Rust builds live in `avr.rs` and
//! `mcu_nostd.rs`; neither runs a physical board.

mod common;

use neuradix_contracts::PrimitiveType;
use neuradix_embedded_codegen::device_vectors::{
    CaseOutcome, MalformedCause, RecordKind, Vector, VectorType,
};
use neuradix_embedded_codegen::{
    CppTarget, DeviceVectorReport, DeviceVectorSet, Execution, Verdict, check_transcript,
    cpp_device_harness, generate_cpp_for_target, generate_nostd_rust, rust_device_harness,
};
use serde_json::Value;

use common::{TempDir, run_cpp_program, run_rust_program, tiny, tiny_vector_file};

/// SHA-256 of the exact fixture bytes. A fixture change must update this
/// deliberately, so reviewers see that the independent vectors changed.
const PINNED_SET_DIGEST: &str =
    "sha256:570465ff7af898b7a8b7875a64a9a62c715279dc8417ee51b23792bb01169057";
/// Derived without Neuradix code by `tests/fixtures/check_device_vectors.py`,
/// which builds the schema ID from the contract YAML under RFC-0024 section 4
/// and hashes the section 5 descriptor; CI runs it.
const INDEPENDENT_WIRE_ID: &str =
    "sha256:886b194151a1034392cdfbb37692f44a756ad9841dae889a5c84b23de39e207a";
/// Fifteen vectors report ENC and DEC; fourteen malformed cases report BAD.
const EXPECTED_RECORDS: usize = 44;

fn set() -> DeviceVectorSet {
    DeviceVectorSet::parse(&tiny_vector_file()).unwrap()
}

fn assert_pass(report: &DeviceVectorReport, transcript: &str) {
    assert_eq!(
        report.verdict,
        Verdict::Pass,
        "report: {report:#?}\ntranscript:\n{transcript}"
    );
    assert_eq!(report.expected, EXPECTED_RECORDS);
    assert_eq!(report.executed, EXPECTED_RECORDS);
    assert_eq!(report.matched, EXPECTED_RECORDS);
    assert!(report.problems.is_empty());
}

#[test]
fn set_digest_and_identity_are_pinned_independently() {
    let set = set();
    assert_eq!(set.digest, PINNED_SET_DIGEST);
    assert_eq!(set.wire_id, INDEPENDENT_WIRE_ID);
    assert_eq!(set.contract, "io.neuradix.test/tiny-telemetry@1.0.0");
    set.check_contract(&tiny()).unwrap();
    // A changed contract no longer matches the pinned layout or identity.
    let mut changed = tiny();
    changed.spec.payload.fields[0].ty = PrimitiveType::Int64;
    let error = set.check_contract(&changed).unwrap_err().to_string();
    assert!(error.contains("differs"), "{error}");
}

#[test]
fn hand_written_bytes_rederive_from_values_without_the_codec() {
    // Read the raw JSON so this check does not rely on the library parser.
    let json: Value = serde_json::from_slice(&tiny_vector_file()).unwrap();
    let layout = json["layout"].as_array().unwrap();
    let vectors = json["vectors"].as_array().unwrap();
    assert_eq!(vectors.len(), 15);
    for vector in vectors {
        let mut derived = Vec::new();
        for (field, value) in layout.iter().zip(vector["values"].as_array().unwrap()) {
            let value = value.as_str().unwrap();
            match field["type"].as_str().unwrap() {
                "bool" => derived.push(u8::from(value == "true")),
                "float32" => derived.extend(
                    u32::from_str_radix(value.strip_prefix("0x").unwrap(), 16)
                        .unwrap()
                        .to_le_bytes(),
                ),
                "int32" => derived.extend(value.parse::<i32>().unwrap().to_le_bytes()),
                "int64" => derived.extend(value.parse::<i64>().unwrap().to_le_bytes()),
                "uint32" => derived.extend(value.parse::<u32>().unwrap().to_le_bytes()),
                "uint64" => derived.extend(value.parse::<u64>().unwrap().to_le_bytes()),
                other => panic!("unexpected type {other}"),
            }
        }
        let written: String = vector["bytes"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .collect();
        let derived: String = derived.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(written, derived, "{}", vector["name"]);
    }
}

#[test]
fn set_covers_required_boundaries_and_refusal_causes() {
    let set = set();
    let column = |ty: VectorType| -> Vec<u64> {
        let i = set.layout.iter().position(|f| f.ty == ty).unwrap();
        set.vectors.iter().map(|v| v.values[i]).collect()
    };
    let has = |ty: VectorType, required: &[u64]| {
        let values = column(ty);
        for bits in required {
            assert!(
                values.contains(bits),
                "{ty:?} lacks {bits:#x}; boundaries must not be removed"
            );
        }
    };
    has(VectorType::Bool, &[0, 1]);
    let i32b = |v: i32| u64::from(v.cast_unsigned());
    has(
        VectorType::Int32,
        &[
            i32b(i32::MIN),
            i32b(i32::MIN + 1),
            i32b(-1),
            0,
            i32b(i32::MAX - 1),
            i32b(i32::MAX),
        ],
    );
    let i64b = i64::cast_unsigned;
    has(
        VectorType::Int64,
        &[
            i64b(i64::MIN),
            i64b(i64::MIN + 1),
            i64b(-1),
            0,
            i64b(i64::MAX - 1),
            i64b(i64::MAX),
        ],
    );
    has(
        VectorType::Uint32,
        &[0, 1, 1 << 31, u64::from(u32::MAX) - 1, u64::from(u32::MAX)],
    );
    has(VectorType::Uint64, &[0, 1, 1 << 63, u64::MAX - 1, u64::MAX]);
    has(
        VectorType::Float32,
        &[
            0x0000_0000, // +0
            0x8000_0000, // -0
            0x0000_0001, // smallest subnormal
            0x007f_ffff, // largest subnormal
            0x0080_0000, // smallest normal
            0x7f7f_ffff, // largest finite
            0xff7f_ffff, // most negative finite
            0x7f80_0000, // +inf
            0xff80_0000, // -inf
            0x7fc0_1234, // quiet NaN with payload
            0xffc0_0001, // negative quiet NaN
            0x7f80_0001, // signalling NaN
            0xffa0_0000, // negative signalling NaN
        ],
    );
    // Byte order: two vectors where every multi-octet field has distinct
    // octets, one with every field's most significant octet below 0x80 and
    // one with every field's most significant octet at 0x80 or above, so
    // sign-extension and negative values are covered.
    let multi: Vec<_> = set.layout.iter().filter(|f| f.size > 1).collect();
    let distinct: Vec<_> = set
        .vectors
        .iter()
        .filter(|v| {
            multi.iter().all(|f| {
                let octets = &v.bytes[f.offset..f.offset + f.size];
                (1..octets.len()).all(|i| !octets[..i].contains(&octets[i]))
            })
        })
        .collect();
    let top = |v: &Vector, high: bool| {
        multi
            .iter()
            .all(|f| (v.bytes[f.offset + f.size - 1] >= 0x80) == high)
    };
    assert!(
        distinct.iter().any(|v| top(v, false)),
        "positive byte order"
    );
    assert!(distinct.iter().any(|v| top(v, true)), "negative byte order");
    let bad = |cause: MalformedCause| -> Vec<_> {
        set.malformed.iter().filter(|m| m.cause == cause).collect()
    };
    let bools: Vec<u8> = bad(MalformedCause::BoolRange)
        .iter()
        .map(|m| m.bytes[0])
        .collect();
    assert_eq!(bools, [2, 0x80, 0xff]);
    let lengths: Vec<usize> = bad(MalformedCause::Length)
        .iter()
        .map(|m| m.bytes.len())
        .collect();
    assert_eq!(lengths, [28, 30, 0]);
    let peers: Vec<&str> = bad(MalformedCause::Peer)
        .iter()
        .map(|m| m.peer_wire_id.as_str())
        .collect();
    let id = INDEPENDENT_WIRE_ID;
    assert!(
        peers.contains(&&id[..id.len() - 1]),
        "prefix of the wire ID"
    );
    assert!(
        peers.contains(&format!("{id}0").as_str()),
        "extended wire ID"
    );
    assert!(peers.contains(&id.to_ascii_uppercase().replace("SHA256", "sha256").as_str()));
    assert!(peers.contains(&""));
    assert!(peers.contains(&"legacy-unversioned"));
    for required in [
        "sha256:f247e1c86fd8b6361352e9d14a303ee75e578214ffbc98c1442e13be6ff560f3", // schema ID
        "sha256:e0900f478cfc19037f021527b76718dd3244963fdaafbd90675e7fa454ef99db", // codec v1
        "sha256:12adfc09fd06670e5aed5ce37d0d87b89593d6e56803d17ff49fc0aac7b0e4e2", // foreign
    ] {
        assert!(peers.contains(&required), "{required}");
    }
}

#[test]
fn parser_refuses_inconsistent_or_ambiguous_sets() {
    let text = String::from_utf8(tiny_vector_file()).unwrap();
    // Each edit must be refused by the rule named in `expect`, not by an
    // earlier rule that happens to catch the same edit.
    let refuse = |from: &str, to: &str, expect: &str, why: &str| {
        assert_eq!(
            text.matches(from).count(),
            1,
            "pattern `{from}` must be unique"
        );
        let changed = text.replacen(from, to, 1);
        let error = DeviceVectorSet::parse(changed.as_bytes())
            .err()
            .unwrap_or_else(|| panic!("accepted: {why}"))
            .to_string();
        assert!(error.contains(expect), "{why}: `{expect}` not in: {error}");
    };
    refuse(
        "\"1735880461161533969\"],\n      \"bytes\": \"01 db0f4940",
        "\"1735880461161533969\"],\n      \"bytes\": \"01 db0f4941",
        "value 0x40490fdb encodes as db0f4940, but the file says db0f4941",
        "a hand-written byte disagrees with its value",
    );
    refuse(
        "\"0x7fc01234\"",
        "\"0x7FC01234\"",
        "`0x7FC01234` is not a canonical float32 value",
        "uppercase float bits",
    );
    // Value and bytes agree, so only the width rule can refuse this.
    refuse(
        "\"0x80000000\", \"0\", \"0\", \"0\", \"0\"],\n      \"bytes\": \"00 00000080",
        "\"0x8000000\", \"0\", \"0\", \"0\", \"0\"],\n      \"bytes\": \"00 00000008",
        "`0x8000000` is not a canonical float32 value",
        "float bits of the wrong width",
    );
    refuse(
        "\"67305985\"",
        "\"+67305985\"",
        "`+67305985` is not a canonical int32 value",
        "non-canonical decimal",
    );
    refuse(
        "\"2147483646\"",
        "\"02147483646\"",
        "`02147483646` is not a canonical int32 value",
        "leading zero",
    );
    refuse(
        "\"4294967295\"",
        "\"4294967296\"",
        "`4294967296` is not a canonical uint32 value",
        "out of range for uint32",
    );
    refuse(
        "\"name\": \"maximum\"",
        "\"name\": \"zeros\"",
        "case name `zeros` is repeated",
        "repeated case name",
    );
    refuse(
        "\"wire_len\": 29",
        "\"wire_len\": 30",
        "wire_len 30 differs from the layout's 29 octets",
        "wire_len disagrees",
    );
    refuse(
        "\"offset\": 17",
        "\"offset\": 18",
        "field `e_unsigned32` starts at 18, expected 17",
        "padding gap",
    );
    refuse(
        "\"name\": \"z_unsigned64\"",
        "\"name\": \"a_unsigned64\"",
        "field `a_unsigned64` breaks canonical name order",
        "layout out of name order",
    );
    refuse(
        "\"format\": \"neuradix.device-vectors.v1\"",
        "\"format\": \"neuradix.device-vectors.v2\"",
        "format `neuradix.device-vectors.v2` is not",
        "unknown format",
    );
    refuse(
        "\"contract\":",
        "\"extra\": 1, \"contract\":",
        "unknown field `extra`",
        "unknown field",
    );
    refuse(
        "\"cause\": \"peer\",\n      \"peer_wire_id\": \"\",",
        "\"cause\": \"peer\",\n      \"peer_wire_id\": \"sha256:886b194151a1034392cdfbb37692f44a756ad9841dae889a5c84b23de39e207a\",",
        "`peer-empty` must isolate cause `peer`, but its data shows []",
        "a malformed case that is actually valid",
    );
    refuse(
        "\"name\": \"bool-high-bit\",\n      \"cause\": \"bool-range\",\n      \"peer_wire_id\": \"sha256:886b194151a1034392cdfbb37692f44a756ad9841dae889a5c84b23de39e207a\"",
        "\"name\": \"bool-high-bit\",\n      \"cause\": \"bool-range\",\n      \"peer_wire_id\": \"legacy-unversioned\"",
        "`bool-high-bit` must isolate cause `bool-range`, but its data shows [BoolRange, Peer]",
        "a malformed case with two causes",
    );
    // A short or long payload that also carries a bad bool octet would not
    // isolate the length check.
    refuse(
        "\"bytes\": \"01 db0f4940 01020304 0102030405060708 11121314 11121314151617\"",
        "\"bytes\": \"02 db0f4940 01020304 0102030405060708 11121314 11121314151617\"",
        "`short-by-one` must isolate cause `length`, but its data shows [BoolRange, Length]",
        "a short payload with a bool octet out of range",
    );
    refuse(
        "\"bytes\": \"01 db0f4940 01020304 0102030405060708 11121314 1112131415161718 00\"",
        "\"bytes\": \"ff db0f4940 01020304 0102030405060708 11121314 1112131415161718 00\"",
        "`long-by-one` must isolate cause `length`, but its data shows [BoolRange, Length]",
        "a long payload with a bool octet out of range",
    );
    refuse(
        "\"peer_wire_id\": \"legacy-unversioned\"",
        "\"peer_wire_id\": \"legacy\\\"unversioned\"",
        "`peer-legacy-unversioned`: peer_wire_id must be at most 96 of",
        "a peer string that cannot be embedded safely",
    );
}

#[test]
fn parser_requires_each_applicable_refusal_cause() {
    let file: Value = serde_json::from_slice(&tiny_vector_file()).unwrap();
    let without = |cause: Option<&str>| -> String {
        let mut changed = file.clone();
        let cases = changed["malformed"].as_array_mut().unwrap();
        cases.retain(|case| cause.is_some_and(|cause| case["cause"] != cause));
        let bytes = serde_json::to_vec(&changed).unwrap();
        DeviceVectorSet::parse(&bytes).unwrap_err().to_string()
    };
    // No malformed case at all, or none for one cause, is refused: the set
    // would otherwise pass with no refusal evidence for that cause.
    for (cause, expect) in [
        (None, "bool-range"),
        (Some("bool-range"), "bool-range"),
        (Some("length"), "length"),
        (Some("peer"), "peer"),
    ] {
        let error = without(cause);
        let expect = format!("a set needs at least one malformed case with cause `{expect}`");
        assert!(error.contains(&expect), "{cause:?}: {error}");
    }

    // A layout without a bool needs no bool-range case, and cannot have one.
    let wire_id = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let mut minimal = serde_json::json!({
        "format": "neuradix.device-vectors.v1",
        "description": "A one-field layout with no bool.",
        "contract": "io.neuradix.test/one-field@1.0.0",
        "codec_id": "neuradix.scalar-le.v2",
        "wire_id": wire_id,
        "wire_len": 4,
        "layout": [{ "name": "a", "type": "uint32", "offset": 0, "size": 4 }],
        "vectors": [{ "name": "one", "values": ["1"], "bytes": "01000000" }],
        "malformed": [
            { "name": "short", "cause": "length", "peer_wire_id": wire_id, "bytes": "010000" },
            { "name": "other-peer", "cause": "peer", "peer_wire_id": "", "bytes": "01000000" }
        ]
    });
    let parsed = DeviceVectorSet::parse(&serde_json::to_vec(&minimal).unwrap()).unwrap();
    assert_eq!(parsed.malformed.len(), 2);
    minimal["malformed"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!(
            { "name": "two", "cause": "bool-range", "peer_wire_id": wire_id, "bytes": "02000000" }
        ));
    let error = DeviceVectorSet::parse(&serde_json::to_vec(&minimal).unwrap())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("`two` must isolate cause `bool-range`, but its data shows []"),
        "{error}"
    );
}

/// Render the transcript a conforming device would produce, from the set's
/// own hand-written data. It tests the checker, not a codec.
fn render(set: &DeviceVectorSet, language: &str) -> Vec<String> {
    let mut lines = vec![
        "boot noise before the run".to_owned(),
        format!("NRXV1 BEGIN {} {} {language}", set.digest, set.wire_id),
        "NRXV1 TOOL compiler fixture 1.0".to_owned(),
    ];
    for vector in &set.vectors {
        let hex: String = vector.bytes.iter().map(|b| format!("{b:02x}")).collect();
        lines.push(format!("NRXV1 ENC {} {} {hex}", vector.name, set.wire_len));
        let fields: Vec<String> = set
            .layout
            .iter()
            .zip(&vector.values)
            .map(|(f, bits)| format!("{bits:0w$x}", w = f.size * 2))
            .collect();
        lines.push(format!("NRXV1 DEC {} {}", vector.name, fields.join(" ")));
    }
    let outcome = if language == "cpp" {
        "refused-unchanged"
    } else {
        "refused"
    };
    for case in &set.malformed {
        lines.push(format!("NRXV1 BAD {} {outcome}", case.name));
    }
    lines.push(format!("NRXV1 END {EXPECTED_RECORDS}"));
    lines
}

fn check(set: &DeviceVectorSet, lines: &[String]) -> DeviceVectorReport {
    check_transcript(set, &lines.join("\n"), Execution::HostNative)
}

#[test]
fn checker_accepts_conforming_transcripts_and_tolerates_framing() {
    let set = set();
    for language in ["cpp", "rust"] {
        let lines = render(&set, language);
        let report = check(&set, &lines);
        assert_pass(&report, &lines.join("\n"));
        assert_eq!(report.ignored_lines, 1);
        assert_eq!(report.tools.len(), 1);
        // CRLF line endings and non-record lines after END are tolerated.
        let mut crlf = lines.join("\r\n");
        crlf.push_str("\r\nafter the run\r\n");
        let report = check_transcript(&set, &crlf, Execution::PhysicalBoard);
        assert_pass(&report, &crlf);
        assert_eq!(report.ignored_lines, 2);
        let json = report.to_json().unwrap();
        assert!(json.contains("\"format\":\"neuradix.device-vector-report.v1\""));
        assert!(json.contains("\"execution\":\"physical-board\""));
        assert!(json.contains("\"verdict\":\"pass\""));
    }
}

#[test]
fn checker_fails_closed_on_every_kind_of_deviation() {
    let set = set();
    let base = render(&set, "cpp");
    let line_of = |prefix: &str| base.iter().position(|l| l.starts_with(prefix)).unwrap();
    let fails = |lines: Vec<String>, why: &str| -> DeviceVectorReport {
        let report = check(&set, &lines);
        assert_eq!(report.verdict, Verdict::Fail, "accepted: {why}");
        assert!(!report.problems.is_empty(), "{why}: no problem recorded");
        report
    };
    let edit = |at: usize, to: &str| {
        let mut lines = base.clone();
        lines[at] = to.to_owned();
        lines
    };

    let enc = line_of("NRXV1 ENC byte-order ");
    let wrong_byte = base[enc].replacen("db0f4940", "db0f4941", 1);
    let report = fails(edit(enc, &wrong_byte), "a wrong encoded byte");
    let case = report
        .cases
        .iter()
        .find(|c| c.kind == RecordKind::Enc && c.name == "byte-order")
        .unwrap();
    assert_eq!(case.outcome, CaseOutcome::Mismatched);
    assert!(case.detail.as_deref().unwrap().contains("db0f4941"));

    let reversed = base[enc].replacen("db0f4940", "40490fdb", 1);
    fails(edit(enc, &reversed), "big-endian float");
    fails(
        edit(enc, "NRXV1 ENC byte-order 0"),
        "encode refused its capacity",
    );
    let dec = line_of("NRXV1 DEC float32-quiet-nan-payload ");
    fails(
        edit(dec, &base[dec].replacen("7fc01234", "7fc00000", 1)),
        "a quieted NaN payload",
    );
    fails(
        edit(dec, "NRXV1 DEC float32-quiet-nan-payload refused"),
        "decoder refused valid bytes",
    );
    let bad = line_of("NRXV1 BAD peer-truncated-wire-id ");
    fails(
        edit(bad, "NRXV1 BAD peer-truncated-wire-id accepted"),
        "prefix peer accepted",
    );
    fails(
        edit(bad, "NRXV1 BAD peer-truncated-wire-id refused-changed"),
        "refusal changed the output",
    );
    fails(
        edit(bad, "NRXV1 BAD peer-truncated-wire-id refused"),
        "C++ refusal without proof of unchanged output",
    );
    let begin = line_of("NRXV1 BEGIN ");
    fails(
        edit(begin, &base[begin].replacen("570465ff", "570465fe", 1)),
        "a different vector set",
    );
    fails(
        edit(
            begin,
            &base[begin].replacen(" sha256:886b", " sha256:886c", 1),
        ),
        "a different device wire ID",
    );
    fails(
        edit(begin, &base[begin].replacen(" cpp", " c", 1)),
        "unknown language",
    );

    let mut missing = base.clone();
    missing.remove(dec);
    let report = fails(missing, "a missing record");
    assert_eq!(report.executed, EXPECTED_RECORDS - 1);
    assert!(
        report
            .cases
            .iter()
            .any(|c| c.outcome == CaseOutcome::Missing)
    );

    let mut duplicated = base.clone();
    duplicated.insert(dec, base[dec].clone());
    fails(duplicated, "a repeated record");

    let mut swapped = base.clone();
    swapped.swap(enc, enc + 1);
    fails(swapped, "records out of order");

    let mut truncated = base.clone();
    truncated.pop();
    fails(truncated, "no END");

    let mut restarted = base.clone();
    restarted.insert(dec, base[begin].clone());
    fails(restarted, "a second BEGIN");

    let mut noise = base.clone();
    noise.insert(dec, "Serial noise inside the run".to_owned());
    fails(noise, "a foreign line inside the run");

    fails(edit(dec, "NRXV1 OVERFLOW"), "an overflowed device line");
    let end = base.len() - 1;
    fails(edit(end, "NRXV1 END 43"), "a wrong END count");
    fails(
        edit(
            enc,
            &base[enc].replacen("ENC byte-order", "ENC not-in-set", 1),
        ),
        "an unknown case",
    );
    fails(
        edit(enc, &base[enc].replacen(" 29 ", " 29  ", 1)),
        "an empty token",
    );

    let mut late_tool = base.clone();
    late_tool.insert(dec, "NRXV1 TOOL late value".to_owned());
    fails(late_tool, "TOOL after the first case");

    fails(
        base.iter()
            .filter(|l| !l.starts_with("NRXV1 BEGIN"))
            .cloned()
            .collect(),
        "no BEGIN",
    );
    let report = check_transcript(&set, "", Execution::HostNative);
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(report.executed, 0);

    // An NRXV1 record outside BEGIN..END fails even when the run itself is
    // complete: the capture missed the start of a run, or the device ran
    // again after END (a reset, or a sketch that calls the harness in a loop).
    for (after_end, record, why) in [
        (true, base[begin].clone(), "a second run after END"),
        (
            true,
            "NRXV1 BAD bool-two accepted".to_owned(),
            "a divergent record after END",
        ),
        (true, "NRXV1 OVERFLOW".to_owned(), "an overflow after END"),
        (false, base[enc].clone(), "a case record before BEGIN"),
        (false, "NRXV1 END 1".to_owned(), "an END before BEGIN"),
    ] {
        let mut lines = base.clone();
        if after_end {
            lines.push(record);
        } else {
            lines.insert(begin, record);
        }
        let report = fails(lines, why);
        let place = if after_end {
            "after END"
        } else {
            "before BEGIN"
        };
        assert!(
            report.problems.iter().any(|p| p.contains(place)),
            "{why}: {:?}",
            report.problems
        );
        assert_eq!(report.matched, EXPECTED_RECORDS, "{why}");
    }
}

fn host_cpp_transcript(target: CppTarget, flags: &[&str]) -> String {
    let set = set();
    let contract = tiny();
    let dir = TempDir::new("device-vectors-cpp");
    let header = generate_cpp_for_target(&contract, target).unwrap();
    std::fs::write(dir.0.join("tiny_telemetry.h"), header.code).unwrap();
    std::fs::write(
        dir.0.join("harness.cpp"),
        cpp_device_harness(&contract, &set).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.0.join("main.cpp"),
        "#include <stdio.h>\n\
         extern \"C\" unsigned long nrxv_run(void);\n\
         extern \"C\" void nrxv_line(const char* line) { puts(line); }\n\
         int main() { return nrxv_run() == 0; }\n",
    )
    .unwrap();
    run_cpp_program(&dir, &["harness.cpp", "main.cpp"], flags)
}

#[test]
fn host_cpp_projection_matches_the_independent_vectors() {
    let set = set();
    // The AVR profile header is the one the AVR job compiles; run it here too.
    for target in [CppTarget::Portable, CppTarget::AvrUno] {
        for flags in [
            &["-O2"][..],
            &[
                "-O1",
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
            ][..],
        ] {
            let transcript = host_cpp_transcript(target, flags);
            let report = check_transcript(&set, &transcript, Execution::HostNative);
            assert_pass(&report, &transcript);
            assert_eq!(report.language.as_deref(), Some("cpp"));
            assert_eq!(
                report.reported_wire_id.as_deref(),
                Some(INDEPENDENT_WIRE_ID)
            );
            println!(
                "NRXV_HOST_CPP_REPORT {} {flags:?}={}",
                target.as_str(),
                report.to_json().unwrap()
            );
        }
    }
}

#[test]
fn host_rust_projection_matches_the_independent_vectors() {
    let set = set();
    let contract = tiny();
    let dir = TempDir::new("device-vectors-rust");
    std::fs::write(
        dir.0.join("tiny.rs"),
        generate_nostd_rust(&contract).unwrap().code,
    )
    .unwrap();
    std::fs::write(
        dir.0.join("harness.rs"),
        rust_device_harness(&contract, &set).unwrap(),
    )
    .unwrap();
    let transcript = run_rust_program(
        &dir,
        "mod codec { include!(\"tiny.rs\"); }\n\
         mod nrxv { include!(\"harness.rs\"); }\n\
         fn main() { nrxv::run(&mut |line: &str| println!(\"{line}\")); }\n",
    );
    let report = check_transcript(&set, &transcript, Execution::HostNative);
    assert_pass(&report, &transcript);
    assert_eq!(report.language.as_deref(), Some("rust"));
    println!("NRXV_HOST_RUST_REPORT={}", report.to_json().unwrap());
}

#[test]
fn harness_emitters_refuse_a_set_for_another_contract() {
    let set = set();
    let other = common::depth();
    for error in [
        cpp_device_harness(&other, &set).unwrap_err(),
        rust_device_harness(&other, &set).unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("does not match contract"),
            "{error}"
        );
    }
}
