//! Enforces the workspace dependency-direction rules from the implementation
//! plan. The packages and their normal dependencies come from
//! `cargo metadata`, so every manifest form cargo accepts is covered:
//! target-specific and dotted tables, quoted keys and renamed (`package =`)
//! dependencies alike. Every workspace package under `crates/`, at any depth,
//! needs a rule. Cargo already prevents dependency *cycles*; this test
//! additionally prevents forbidden *directions* (for example, `contracts` must
//! depend on no internal crate, and nothing may depend on `cli` or `testkit`
//! as a normal dependency). Dev and build dependencies are not checked.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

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

/// A workspace package as `cargo metadata` reports it.
#[derive(Debug)]
struct Package {
    name: String,
    /// The directory holding the package's `Cargo.toml`, canonicalised.
    dir: PathBuf,
    /// Internal (`neuradix-*`) normal dependencies, by real package name.
    internal: BTreeSet<String>,
}

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|e| panic!("canonicalise {}: {e}", path.display()))
}

/// Every member of the workspace rooted at `root`, from
/// `cargo metadata --no-deps`, which reads no registry.
fn workspace_packages(root: &Path) -> Vec<Package> {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("cargo metadata JSON");
    let mut packages: Vec<Package> = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .map(|package| {
            let manifest = PathBuf::from(package["manifest_path"].as_str().expect("manifest_path"));
            Package {
                name: package["name"].as_str().expect("package name").to_owned(),
                dir: canonical(manifest.parent().expect("manifest directory")),
                internal: internal_dependencies(package),
            }
        })
        .collect();
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    packages
}

/// The internal (`neuradix-*`) normal dependencies of one `cargo metadata`
/// package: every dependency with no `kind`, target-specific ones included,
/// by real package name even where the dependency is renamed. Dev (`"dev"`)
/// and build (`"build"`) dependencies are left out.
fn internal_dependencies(package: &Value) -> BTreeSet<String> {
    package["dependencies"]
        .as_array()
        .expect("dependencies")
        .iter()
        .filter(|dependency| dependency["kind"].is_null())
        .map(|dependency| dependency["name"].as_str().expect("dependency name"))
        .filter(|name| name.starts_with("neuradix-"))
        .map(str::to_owned)
        .collect()
}

/// Every workspace package whose manifest is under `crates/`, at any depth.
/// The layering and registration checks both start from this list, so a new
/// crate cannot escape them by being left out of a hand-written list.
fn workspace_crates() -> Vec<Package> {
    let crates = canonical(&workspace_root().join("crates"));
    let found: Vec<Package> = workspace_packages(&workspace_root())
        .into_iter()
        .filter(|package| package.dir.starts_with(&crates))
        .collect();
    assert!(
        found
            .iter()
            .any(|package| package.name == env!("CARGO_PKG_NAME")),
        "cargo metadata lists no {} under crates/",
        env!("CARGO_PKG_NAME")
    );
    found
}

/// Directories under `dir`, at any depth, that hold a `Cargo.toml`. Build
/// output and hidden directories are skipped.
fn manifest_dirs(dir: &Path, found: &mut Vec<PathBuf>) {
    if dir.join("Cargo.toml").is_file() {
        found.push(canonical(dir));
    }
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("directory entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_dir() && name != "target" && !name.starts_with('.') {
            manifest_dirs(&path, found);
        }
    }
}

#[test]
fn crate_dependencies_respect_the_layering() {
    for package in workspace_crates() {
        let permitted = allowed(&package.name);
        for dependency in &package.internal {
            assert!(
                permitted.contains(dependency.as_str()),
                "`{}` must not depend on `{dependency}` (allowed: {permitted:?})",
                package.name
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
        .map(|package| package.name)
        .filter(|name| registered(name).is_none())
        .collect();
    assert!(
        unregistered.is_empty(),
        "crates missing from the dependency-boundary test: {unregistered:?}"
    );
}

/// A package directory under `crates/` that is not a workspace member would be
/// left out of `cargo metadata`, and so of the checks above.
#[test]
fn every_manifest_under_crates_is_a_workspace_member() {
    let members: BTreeSet<PathBuf> = workspace_crates()
        .into_iter()
        .map(|package| package.dir)
        .collect();
    let mut found = Vec::new();
    manifest_dirs(&workspace_root().join("crates"), &mut found);
    let strays: Vec<&PathBuf> = found.iter().filter(|dir| !members.contains(*dir)).collect();
    assert!(
        strays.is_empty(),
        "manifests under crates/ that are not workspace members: {strays:?}"
    );
}

/// A rule for a package that does not exist, or a second rule for one crate,
/// would let the rules drift from the workspace.
#[test]
fn every_rule_names_workspace_crates() {
    let scanned: BTreeSet<String> = workspace_crates()
        .into_iter()
        .map(|package| package.name)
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

/// Builds a throwaway workspace whose manifests use every dependency form
/// cargo accepts, and requires each internal normal dependency to be found,
/// including in a nested member, while dev and build dependencies are not.
#[test]
fn every_normal_dependency_form_is_read() {
    let root = std::env::temp_dir().join(format!("neuradix-architecture-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create directory");
        std::fs::write(&path, text).expect("write file");
    };
    write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"a\", \"deep/nested/b\", \"c\", \"d\", \"e\", \"f\", \"g\", \"h\", \"i\"]\n",
    );
    let package = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n")
    };
    for (dir, name) in [
        ("deep/nested/b", "neuradix-b"),
        ("c", "neuradix-c"),
        ("d", "neuradix-d"),
        ("e", "neuradix-e"),
        ("f", "neuradix-f"),
        ("g", "neuradix-g"),
        ("h", "neuradix-h"),
        ("i", "neuradix-i"),
    ] {
        write(&format!("{dir}/Cargo.toml"), &package(name));
        write(&format!("{dir}/src/lib.rs"), "");
    }
    write(
        "a/Cargo.toml",
        &(package("neuradix-a")
            + r#"
[dependencies] # internal crates
"neuradix-b" = { path = "../deep/nested/b" }
renamed = { package = "neuradix-c", path = "../c" }

[dependencies."neuradix-d"]
path = "../d"

[target.'cfg(unix)'.dependencies.neuradix-e]
path = "../e"

[target.'cfg(windows)'.dependencies]
neuradix-f = { path = "../f" }

[target.'cfg(target_os = "none")']
dependencies.neuradix-g = { path = "../g" }

[dev-dependencies]
neuradix-h = { path = "../h" }

[build-dependencies]
neuradix-i = { path = "../i" }
"#),
    );
    write("a/src/lib.rs", "");
    let packages = workspace_packages(&root);
    let _ = std::fs::remove_dir_all(&root);

    let a = packages
        .iter()
        .find(|package| package.name == "neuradix-a")
        .expect("neuradix-a");
    let expected: BTreeSet<String> = [
        "neuradix-b",
        "neuradix-c",
        "neuradix-d",
        "neuradix-e",
        "neuradix-f",
        "neuradix-g",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(a.internal, expected);
    assert!(
        packages.iter().any(|package| package.name == "neuradix-b"),
        "the nested member is listed"
    );
}
