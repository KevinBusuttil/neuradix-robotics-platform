//! The `explain` command: reconstruct a command's causal lineage from a recording.

use std::collections::HashMap;
use std::path::Path;

use neuradix_record::{NativeReadLimits, RawRecord};
use neuradix_safety::{CommandLineage, LINEAGE_CHANNEL};
use serde_json::{Value, json};

use crate::app::record::load;
use crate::app::{AppError, Outcome};
use crate::exit::ExitCode;

/// `neuradix explain command <recording> --at <nanos>`
///
/// Selects the command-lineage record nearest `at_nanos` and renders its causal
/// chain: originating sensor input -> requested command -> authority/constraint
/// outcome -> applied value.
///
/// Native input is bounded by `limits`. Every lineage record is decoded once,
/// whatever the manifest says: a channel id the manifest lists more than once
/// is read once, in the order of its first listing.
pub fn command(file: &Path, at_nanos: i128, limits: NativeReadLimits) -> Result<Outcome, AppError> {
    let loaded = load(file, limits)?;
    let recording = loaded.recording();

    // The well-known lineage channel(s), each id once, in first-listed order.
    let mut slots: HashMap<u16, usize> = HashMap::new();
    for channel in &recording.manifest().channels {
        if channel.name == LINEAGE_CHANNEL {
            let next = slots.len();
            slots.entry(channel.id).or_insert(next);
        }
    }

    // Group the lineage records by channel in one pass, keeping recorded order.
    let mut grouped: Vec<Vec<&RawRecord>> = vec![Vec::new(); slots.len()];
    for record in recording.records() {
        if let Some(&slot) = slots.get(&record.channel_id) {
            grouped[slot].push(record);
        }
    }

    // Select the lineage record closest in time to the requested instant; the
    // first of equally close records wins. Every record is decoded, so a
    // corrupt one is reported even when it would not be chosen.
    let mut chosen: Option<(u128, CommandLineage)> = None;
    for record in grouped.into_iter().flatten() {
        let lineage = CommandLineage::from_json_bytes(&record.payload).map_err(|e| {
            AppError::message(
                ExitCode::GeneralFailure,
                format!("corrupt command-lineage record: {e}"),
            )
        })?;
        // `abs_diff` cannot overflow, unlike a subtraction of extreme instants.
        let distance = lineage.at_nanos.abs_diff(at_nanos);
        if chosen.as_ref().is_none_or(|(best, _)| distance < *best) {
            chosen = Some((distance, lineage));
        }
    }

    let Some((_, chosen)) = chosen else {
        return Err(AppError::message(
            ExitCode::GeneralFailure,
            format!(
                "recording `{}` contains no command lineage (channel `{LINEAGE_CHANNEL}`)",
                file.display()
            ),
        ));
    };
    // The report holds both instants as JSON numbers, which serde_json limits
    // to the signed or unsigned 64-bit range; building it outside that range
    // used to panic. Only this step changes: every earlier error stands.
    if !reportable(at_nanos) {
        return Err(AppError::message(
            ExitCode::InvalidUse,
            format!(
                "`--at` {at_nanos} ns cannot be reported: {}",
                reportable_range()
            ),
        ));
    }
    if !reportable(chosen.at_nanos) {
        return Err(AppError::message(
            ExitCode::GeneralFailure,
            format!(
                "command-lineage record at {} ns cannot be reported: {}",
                chosen.at_nanos,
                reportable_range()
            ),
        ));
    }

    let requested = if chosen.requested.is_finite() {
        json!(chosen.requested)
    } else if chosen.requested.is_nan() {
        json!("NaN")
    } else if chosen.requested.is_sign_positive() {
        json!("Infinity")
    } else {
        json!("-Infinity")
    };
    let chain = vec![
        json!({
            "stage": "sensor",
            "source": chosen.origin.source,
            "quantity": chosen.origin.quantity,
            "value": chosen.origin.value,
            "unit": chosen.origin.unit,
        }),
        json!({ "stage": "control", "requested": requested }),
        json!({
            "stage": "authority-and-constraints",
            "outcome": chosen.outcome,
            "actedRules": chosen.acted_rules,
            "rejectReason": chosen.reject_reason,
        }),
        json!({ "stage": "applied", "value": chosen.applied }),
    ];

    let data = json!({
        "requestedAtNanos": at_nanos,
        "command": {
            "trace": chosen.trace,
            "atNanos": chosen.at_nanos,
            "clockDomain": chosen.clock_domain,
            "holder": chosen.holder,
            "capability": chosen.capability,
            "outcome": chosen.outcome,
            "applied": chosen.applied,
        },
        "lineage": Value::Array(chain),
    });

    Ok(Outcome::new(data))
}

/// Whether the JSON report can hold `nanos` as a number: serde_json takes a
/// signed or an unsigned 64-bit integer.
fn reportable(nanos: i128) -> bool {
    (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(&nanos)
}

fn reportable_range() -> String {
    format!("instants must be between {} and {} ns", i64::MIN, u64::MAX)
}
