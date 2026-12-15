//! Enforces the workspace dependency-direction rules from the implementation
//! plan by inspecting the normal dependency tables (`[dependencies]`,
//! `[dependencies.<name>]` and target-specific `[target.*.dependencies]`) of
//! every package under `crates/`. Cargo already prevents dependency *cycles*;
//! this test additionally prevents forbidden *directions* (for example,
//! `contracts` must depend on no internal crate, and nothing may depend on
//! `cli` or `testkit` as a normal dependency).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The internal (non-dev) dependencies each crate is permitted to have. Every
/// package under `crates/` needs exactly one rule, and every rule must name
/// packages under `crates/`.
const RULES: &[(&str, &[&str])] = &[
    ("neuradix-contracts", &[]),
    ("neuradix-time", &[]),
    // A04.2 shares validity without pulling the host runtime into MCU gates.
    ("neuradix-command-core", &["neuradix-time"]),
    ("neuradix-transport-api", &["neuradix-contracts"]),
    ("neuradix-runtime", &["neuradix-contracts", "neuradix-time"]),
    ("neuradix-record", &["neuradix-contracts", "neuradix-time"]),
    (
        "neuradix-safety",
        &["neuradix-time", "neuradix-runtime", "neuradix-command-core"],
    ),
    ("neuradix-python", &["neuradix-runtime"]),
    ("neuradix-graph", &["neuradix-contracts"]),
    ("neuradix-sim", &["neuradix-time"]),
    ("neuradix-studio", &["neuradix-record", "neuradix-time"]),
    (
        "neuradix-embedded-core",
        &["neuradix-time", "neuradix-command-core"],
    ),
    // A04.2 binds full source metadata to existing framing; still no host
    // runtime, allocation or std dependency on the embedded path.
    (
        "neuradix-embedded-transport",
        &["neuradix-embedded-core", "neuradix-time"],
    ),
    ("neuradix-embedded-codegen", &["neuradix-contracts"]),
    // WP-A02.5 host reference gateway: verified compact-channel routing over
    // the embedded framing and envelope; no host runtime, recording or CLI.
    (
        "neuradix-gateway",
        &[
            "neuradix-contracts",
            "neuradix-embedded-core",
            "neuradix-embedded-transport",
        ],
    ),
    (
        "neuradix-cli",
        &[
            "neuradix-contracts",
            "neuradix-time",
            "neuradix-runtime",
            "neuradix-record",
            "neuradix-safety",
            "neuradix-graph",
            "neuradix-studio",
            "neuradix-embedded-codegen",
        ],
    ),
    (
        "neuradix-testkit",
        &[
            "neuradix-contracts",
            "neuradix-time",
            "neuradix-runtime",
            "neuradix-transport-api",
        ],
    ),
];

/// The internal (non-dev) dependencies a crate is permitted to have.
fn allowed(crate_name: &str) -> BTreeSet<&'static str> {
    registered(crate_name)
        .unwrap_or_else(|| panic!("unknown crate `{crate_name}` in dependency-boundary test"))
}

/// The permitted internal dependencies of a registered crate, or `None` for a
/// crate this test does not know.
fn registered(crate_name: &str) -> Option<BTreeSet<&'static str>> {
    RULES
        .iter()
        .find(|(name, _)| *name == crate_name)
        .map(|(_, deps)| deps.iter().copied().collect())
}

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR = <root>/crates/testkit
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The `name` key of a manifest's `[package]` table.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == "[package]";
            continue;
        }
        if in_package
            && let Some(value) = trimmed.strip_prefix("name")
            && let Some(value) = value.trim_start().strip_prefix('=')
        {
            return Some(value.trim().trim_matches('"').to_owned());
        }
    }
    None
}

/// Every package under `crates/`, as (name, manifest path), sorted by name.
/// The layering and registration checks both start from this scan, so a new
/// crate cannot escape them by being left out of a hand-written list.
fn workspace_crates() -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(workspace_root().join("crates")).expect("read crates/") {
        let manifest_path = entry.expect("crates/ entry").path().join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let name = package_name(&read(&manifest_path))
            .unwrap_or_else(|| panic!("no package name in {}", manifest_path.display()));
        found.push((name, manifest_path));
    }
    found.sort();
    assert!(
        found.iter().any(|(name, _)| name == env!("CARGO_PKG_NAME")),
        "the scan of crates/ did not find {}",
        env!("CARGO_PKG_NAME")
    );
    found
}

/// Extract internal (`neuradix-*`) dependency names from the normal
/// dependency tables of a Cargo manifest: `[dependencies]`, target-specific
/// `[target.<cfg>.dependencies]` and `[dependencies.<name>]`. Dev and build
/// dependencies are ignored.
fn internal_dependencies(manifest: &str) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            let table = trimmed.trim_start_matches('[').trim_end_matches(']').trim();
            if let Some(name) = table.strip_prefix("dependencies.") {
                if name.starts_with("neuradix-") {
                    deps.insert(name.to_owned());
                }
                in_deps = false;
            } else {
                in_deps = table == "dependencies"
                    || (table.starts_with("target.") && table.ends_with(".dependencies"));
            }
            continue;
        }
        if in_deps
            && trimmed.starts_with("neuradix-")
            && let Some(name) = trimmed.split(['=', ' ']).next()
        {
            deps.insert(name.to_owned());
        }
    }
    deps
}

#[test]
fn crate_dependencies_respect_the_layering() {
    for (name, manifest_path) in workspace_crates() {
        let permitted = allowed(&name);
        for dep in internal_dependencies(&read(&manifest_path)) {
            assert!(
                permitted.contains(dep.as_str()),
                "`{name}` must not depend on `{dep}` (allowed: {permitted:?})"
            );
        }
    }
}

/// Every crate under `crates/` must have a rule, so that a new crate fails
/// this test instead of escaping the dependency rules unchecked.
#[test]
fn every_workspace_crate_is_registered() {
    let unregistered: Vec<String> = workspace_crates()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| registered(name).is_none())
        .collect();
    assert!(
        unregistered.is_empty(),
        "crates missing from the dependency-boundary test: {unregistered:?}"
    );
}

/// A rule for a package that does not exist, or a second rule for one crate,
/// would let the rules drift from the workspace.
#[test]
fn every_rule_names_workspace_crates() {
    let scanned: BTreeSet<String> = workspace_crates()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let mut seen = BTreeSet::new();
    for (name, deps) in RULES {
        assert!(seen.insert(*name), "`{name}` has more than one rule");
        assert!(
            scanned.contains(*name),
            "rule for `{name}`, which is not a package under crates/"
        );
        for dep in *deps {
            assert!(
                scanned.contains(*dep),
                "`{name}` is allowed `{dep}`, which is not a package under crates/"
            );
        }
    }
}

#[test]
fn package_name_reads_only_the_package_table() {
    let manifest = r#"
[package]
name = "neuradix-example"
version = "0.1.0"

[[bin]]
name = "neuradix"
"#;
    assert_eq!(package_name(manifest).as_deref(), Some("neuradix-example"));
    assert_eq!(package_name("[[bin]]\nname = \"neuradix\"\n"), None);
}

#[test]
fn dependency_parser_reads_every_normal_dependency_table() {
    let manifest = r#"
[package]
name = "neuradix-example"

[dependencies]
neuradix-contracts = { workspace = true }
serde = "1"

[target.'cfg(target_os = "linux")'.dependencies]
neuradix-runtime = { workspace = true }

[dependencies.neuradix-time]
workspace = true

[dev-dependencies]
neuradix-cli = { workspace = true }

[build-dependencies]
neuradix-testkit = { workspace = true }
"#;
    let found = internal_dependencies(manifest);
    let expected: BTreeSet<String> = ["neuradix-contracts", "neuradix-runtime", "neuradix-time"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(found, expected);
}
