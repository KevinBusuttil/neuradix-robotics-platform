//! Keeps the `neuradix-time` clock domains and the `neuradix-contracts`
//! `clockDomain` vocabulary in step (RFC-0003).
//!
//! The two crates deliberately do not depend on one another, so nothing else
//! stops their lists from drifting apart. The exhaustive matches below fail to
//! compile when either enum gains a variant, and the assertions fail when a
//! spelling, an `ALL` list or a parser disagrees.

use neuradix_contracts::ClockDomainRef;
use neuradix_time::ClockDomain;

/// Every `neuradix-time` domain. The exhaustive match makes a new variant a
/// compile error here until it is listed.
fn time_domains() -> Vec<ClockDomain> {
    let all = [
        ClockDomain::Monotonic,
        ClockDomain::Utc,
        ClockDomain::Sensor,
        ClockDomain::Simulation,
        ClockDomain::Replay,
    ];
    for domain in all {
        match domain {
            ClockDomain::Monotonic
            | ClockDomain::Utc
            | ClockDomain::Sensor
            | ClockDomain::Simulation
            | ClockDomain::Replay => {}
        }
    }
    all.to_vec()
}

/// Every `neuradix-contracts` domain, guarded the same way.
fn contract_domains() -> Vec<ClockDomainRef> {
    let all = [
        ClockDomainRef::Monotonic,
        ClockDomainRef::Utc,
        ClockDomainRef::Sensor,
        ClockDomainRef::Simulation,
        ClockDomainRef::Replay,
    ];
    for domain in all {
        match domain {
            ClockDomainRef::Monotonic
            | ClockDomainRef::Utc
            | ClockDomainRef::Sensor
            | ClockDomainRef::Simulation
            | ClockDomainRef::Replay => {}
        }
    }
    all.to_vec()
}

#[test]
fn all_lists_are_identical() {
    assert_eq!(ClockDomain::ALL, ClockDomainRef::ALL);
}

#[test]
fn every_variant_is_listed_once_with_the_same_spelling() {
    let time: Vec<&str> = time_domains()
        .into_iter()
        .map(ClockDomain::as_str)
        .collect();
    let contracts: Vec<&str> = contract_domains()
        .into_iter()
        .map(ClockDomainRef::as_str)
        .collect();
    assert_eq!(time, ClockDomain::ALL);
    assert_eq!(contracts, ClockDomainRef::ALL);
}

#[test]
fn both_parsers_accept_every_listed_spelling() {
    for spelling in ClockDomain::ALL {
        let time = ClockDomain::parse(spelling)
            .unwrap_or_else(|| panic!("neuradix-time rejects `{spelling}`"));
        let contract = ClockDomainRef::parse(spelling)
            .unwrap_or_else(|| panic!("neuradix-contracts rejects `{spelling}`"));
        assert_eq!(time.as_str(), *spelling);
        assert_eq!(contract.as_str(), *spelling);
    }
}

#[test]
fn both_parsers_reject_the_same_unsupported_spellings() {
    // Spec §14.1 domains that are reserved but not implemented, plus near
    // misses that must not be accepted by either crate.
    for spelling in [
        "synchronized_monotonic",
        "gnss",
        "Monotonic",
        "UTC",
        " sensor",
        "",
    ] {
        assert!(
            ClockDomain::parse(spelling).is_none(),
            "neuradix-time accepts `{spelling}`"
        );
        assert!(
            ClockDomainRef::parse(spelling).is_none(),
            "neuradix-contracts accepts `{spelling}`"
        );
    }
}
