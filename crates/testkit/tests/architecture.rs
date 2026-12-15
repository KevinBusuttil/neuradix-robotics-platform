//! Enforces the workspace dependency-direction rules from the implementation
//! plan by inspecting each crate's normal dependency tables (`[dependencies]`,
//! `[dependencies.<name>]` and target-specific `[target.*.dependencies]`). Cargo already
//! prevents dependency *cycles*; this test additionally prevents forbidden
//! *directions* (for example, `contracts` must depend on no internal crate, and
//! nothing may depend on `cli` or `testkit` as a normal dependency).

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The internal (non-dev) dependencies each crate is permitted to have.
fn allowed(crate_name: &str) -> BTreeSet<&'static str> {
    registered(crate_name)
        .unwrap_or_else(|| panic!("unknown crate `{crate_name}` in dependency-boundary test"))
}

/// The permitted internal dependencies of a registered crate, or `None` for a
/// crate this test does not know.
fn registered(crate_name: &str) -> Option<BTreeSet<&'static str>> {
    Some(match crate_name {
        "neuradix-contracts" => BTreeSet::new(),
        "neuradix-time" => BTreeSet::new(),
        // A04.2 shares validity without pulling the host runtime into MCU gates.
        "neuradix-command-core" => ["neuradix-time"].into_iter().collect(),
        "neuradix-transport-api" => ["neuradix-contracts"].into_iter().collect(),
        "neuradix-runtime" => ["neuradix-contracts", "neuradix-time"]
            .into_iter()
            .collect(),
        "neuradix-record" => ["neuradix-contracts", "neuradix-time"]
            .into_iter()
            .collect(),
        "neuradix-safety" => ["neuradix-time", "neuradix-runtime", "neuradix-command-core"]
            .into_iter()
            .collect(),
        "neuradix-python" => ["neuradix-runtime"].into_iter().collect(),
        "neuradix-graph" => ["neuradix-contracts"].into_iter().collect(),
        "neuradix-sim" => ["neuradix-time"].into_iter().collect(),
        "neuradix-studio" => ["neuradix-record", "neuradix-time"].into_iter().collect(),
        "neuradix-embedded-core" => ["neuradix-time", "neuradix-command-core"]
            .into_iter()
            .collect(),
        // A04.2 binds full source metadata to existing framing; still no host
        // runtime, allocation or std dependency on the embedded path.
        "neuradix-embedded-transport" => ["neuradix-embedded-core", "neuradix-time"]
            .into_iter()
            .collect(),
        "neuradix-embedded-codegen" => ["neuradix-contracts"].into_iter().collect(),
        // WP-A02.5 host reference gateway: verified compact-channel routing over
        // the embedded framing and envelope; no host runtime, recording or CLI.
        "neuradix-gateway" => [
            "neuradix-contracts",
            "neuradix-embedded-core",
            "neuradix-embedded-transport",
        ]
        .into_iter()
        .collect(),
        "neuradix-cli" => [
            "neuradix-contracts",
            "neuradix-time",
            "neuradix-runtime",
            "neuradix-record",
            "neuradix-safety",
            "neuradix-graph",
            "neuradix-studio",
            "neuradix-embedded-codegen",
        ]
        .into_iter()
        .collect(),
        "neuradix-testkit" => [
            "neuradix-contracts",
            "neuradix-time",
            "neuradix-runtime",
            "neuradix-transport-api",
        ]
        .into_iter()
        .collect(),
        _ => return None,
    })
}

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR = <root>/crates/testkit
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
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
    let root = workspace_root();
    let crates = [
        "neuradix-contracts",
        "neuradix-time",
        "neuradix-command-core",
        "neuradix-transport-api",
        "neuradix-runtime",
        "neuradix-record",
        "neuradix-safety",
        "neuradix-python",
        "neuradix-graph",
        "neuradix-sim",
        "neuradix-studio",
        "neuradix-embedded-core",
        "neuradix-embedded-transport",
        "neuradix-embedded-codegen",
        "neuradix-gateway",
        "neuradix-cli",
        "neuradix-testkit",
    ];
    // Map crate name -> manifest path.
    let manifest_dirs = [
        ("neuradix-contracts", "crates/contracts"),
        ("neuradix-time", "crates/time"),
        ("neuradix-command-core", "crates/command-core"),
        ("neuradix-transport-api", "crates/transport-api"),
        ("neuradix-runtime", "crates/runtime"),
        ("neuradix-record", "crates/record"),
        ("neuradix-safety", "crates/safety"),
        ("neuradix-python", "crates/python"),
        ("neuradix-graph", "crates/graph"),
        ("neuradix-sim", "crates/sim"),
        ("neuradix-studio", "crates/studio"),
        ("neuradix-embedded-core", "crates/embedded-core"),
        ("neuradix-embedded-transport", "crates/embedded-transport"),
        ("neuradix-embedded-codegen", "crates/embedded-codegen"),
        ("neuradix-gateway", "crates/gateway"),
        ("neuradix-cli", "crates/cli"),
        ("neuradix-testkit", "crates/testkit"),
    ];

    for (name, dir) in manifest_dirs {
        assert!(crates.contains(&name));
        let manifest_path = root.join(dir).join("Cargo.toml");
        let manifest = std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", manifest_path.display()));
        let deps = internal_dependencies(&manifest);
        let permitted = allowed(name);
        for dep in &deps {
            assert!(
                permitted.contains(dep.as_str()),
                "`{name}` must not depend on `{dep}` (allowed: {permitted:?})"
            );
        }
    }
}

/// Every crate under `crates/` must be registered above, so that a new crate
/// fails this test instead of escaping the dependency rules unchecked.
#[test]
fn every_workspace_crate_is_registered() {
    let root = workspace_root();
    let mut unregistered = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).expect("read crates/") {
        let path = entry.expect("crates/ entry").path();
        let manifest_path = path.join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let manifest = std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", manifest_path.display()));
        let name = manifest
            .lines()
            .find_map(|line| {
                let line = line.trim();
                let value = line.strip_prefix("name")?.trim_start().strip_prefix('=')?;
                Some(value.trim().trim_matches('"').to_owned())
            })
            .unwrap_or_else(|| panic!("no package name in {}", manifest_path.display()));
        if registered(&name).is_none() {
            unregistered.push(name);
        }
    }
    assert!(
        unregistered.is_empty(),
        "crates missing from the dependency-boundary test: {unregistered:?}"
    );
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
