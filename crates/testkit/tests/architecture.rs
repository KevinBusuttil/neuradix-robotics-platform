//! Enforces the workspace dependency-direction rules from the implementation
//! plan. The packages and their normal dependencies come from
//! `cargo metadata`, so target-specific and dotted tables, quoted keys,
//! inherited, optional and renamed (`package =`) dependencies are all read.
//! A dependency is internal when it names a workspace package, wherever cargo
//! takes it from. Every workspace package under `crates/`, at any depth, needs
//! a rule, and every workspace package must be under `crates/` or
//! `examples/`. Every local path package that `Cargo.lock` records must be a
//! workspace member, so no excluded or outside package can stand between two
//! crates, whatever brings it in. Cargo already prevents dependency *cycles*;
//! this test additionally prevents forbidden *directions* (for example,
//! `contracts` must depend on no internal crate, and nothing may depend on
//! `cli` or `testkit` as a normal dependency). Not checked: dev and build
//! dependencies, the dependencies of example packages, and dependencies that
//! arrive through registry or git packages. One exception: no package,
//! examples included, may depend on `neuradix-actuator-binding` by any
//! dependency kind unless `ACTUATOR_BINDING_USERS` lists it.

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
    // WP-A08 (M02.06): the only crate that joins a resolved graph to the host
    // actuator adapter. Only packages in `ACTUATOR_BINDING_USERS` may depend
    // on it, and the simulation, recording, runtime and studio crates must
    // not reach it or safety.
    (
        "neuradix-actuator-binding",
        &["neuradix-graph", "neuradix-safety", "neuradix-time"],
    ),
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
    version: String,
    /// The directory holding the package's `Cargo.toml`, as cargo reports it.
    reported: PathBuf,
    /// The same directory, canonicalised.
    dir: PathBuf,
    /// Normal dependencies on workspace packages, by real package name.
    internal: BTreeSet<String>,
    /// Normal path dependencies: real package name and canonical directory.
    path_deps: Vec<(String, PathBuf)>,
}

/// WP-A08 (M02.06): the packages that may depend on `neuradix-actuator-binding`,
/// by any dependency kind. None yet: the trusted setup that binds a reviewed
/// deployment is not part of this workspace.
const ACTUATOR_BINDING_USERS: &[&str] = &[];

/// What `cargo metadata --no-deps` reports for a workspace.
struct Workspace {
    packages: Vec<Package>,
    /// The build-output directory, canonicalised where it exists.
    target_dir: PathBuf,
}

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|e| panic!("canonicalise {}: {e}", path.display()))
}

/// `cargo metadata --no-deps` for the workspace rooted at `root`, which reads
/// no registry.
fn metadata(root: &Path) -> Value {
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
    serde_json::from_slice(&output.stdout).expect("cargo metadata JSON")
}

/// Every member of the workspace rooted at `root`, from
/// `cargo metadata --no-deps`.
fn workspace(root: &Path) -> Workspace {
    let metadata = metadata(root);
    let listed = metadata["packages"].as_array().expect("packages");
    let names: BTreeSet<&str> = listed
        .iter()
        .map(|package| package["name"].as_str().expect("package name"))
        .collect();
    let mut packages: Vec<Package> = listed
        .iter()
        .map(|package| {
            let manifest = Path::new(package["manifest_path"].as_str().expect("manifest_path"));
            let reported = manifest.parent().expect("manifest directory").to_path_buf();
            Package {
                name: package["name"].as_str().expect("package name").to_owned(),
                version: package["version"]
                    .as_str()
                    .expect("package version")
                    .to_owned(),
                dir: canonical(&reported),
                reported,
                internal: internal_dependencies(package, &names),
                path_deps: normal_dependencies(package)
                    .filter_map(|dependency| {
                        let path = dependency["path"].as_str()?;
                        Some((
                            dependency["name"]
                                .as_str()
                                .expect("dependency name")
                                .to_owned(),
                            canonical(Path::new(path)),
                        ))
                    })
                    .collect(),
            }
        })
        .collect();
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    let target_dir = PathBuf::from(
        metadata["target_directory"]
            .as_str()
            .expect("target_directory"),
    );
    Workspace {
        packages,
        target_dir: std::fs::canonicalize(&target_dir).unwrap_or(target_dir),
    }
}

/// Dependencies with no `kind`: normal ones, target-specific ones included.
/// Dev (`"dev"`) and build (`"build"`) dependencies are left out.
fn normal_dependencies(package: &Value) -> impl Iterator<Item = &Value> {
    package["dependencies"]
        .as_array()
        .expect("dependencies")
        .iter()
        .filter(|dependency| dependency["kind"].is_null())
}

/// The normal dependencies of one `cargo metadata` package on workspace
/// packages, by real package name even where the dependency is renamed, and
/// whether it is declared by path, workspace, registry, git or `[patch]`.
fn internal_dependencies(package: &Value, workspace: &BTreeSet<&str>) -> BTreeSet<String> {
    normal_dependencies(package)
        .map(|dependency| dependency["name"].as_str().expect("dependency name"))
        .filter(|name| workspace.contains(name))
        .map(str::to_owned)
        .collect()
}

/// Packages that `Cargo.lock` records without a `source`, which makes them
/// local path packages, and that are not workspace members, as
/// `name version`. Cargo writes the lock file, and CI builds with `--locked`,
/// so it lists every package the workspace resolves, for every dependency
/// kind and platform and through any `[patch]` entry.
fn local_packages_outside(root: &Path, packages: &[Package]) -> Vec<String> {
    let lock = std::fs::read_to_string(root.join("Cargo.lock"))
        .unwrap_or_else(|e| panic!("read {}: {e}", root.join("Cargo.lock").display()));
    let members: BTreeSet<(&str, &str)> = packages
        .iter()
        .map(|package| (package.name.as_str(), package.version.as_str()))
        .collect();
    let (mut outside, mut entry) = (Vec::new(), None::<(String, String, bool)>);
    for line in lock.lines().chain(std::iter::once("[end]")) {
        if line.starts_with('[') {
            if let Some((name, version, false)) = entry.take()
                && !members.contains(&(name.as_str(), version.as_str()))
            {
                outside.push(format!("{name} {version}"));
            }
            if line == "[[package]]" {
                entry = Some((String::new(), String::new(), false));
            }
        } else if let Some((name, version, sourced)) = entry.as_mut() {
            if let Some(value) = line.strip_prefix("name = ") {
                *name = value.trim_matches('"').to_owned();
            } else if let Some(value) = line.strip_prefix("version = ") {
                *version = value.trim_matches('"').to_owned();
            } else if line.starts_with("source = ") {
                *sourced = true;
            }
        }
    }
    outside
}

/// Whether a package is under `dir`, either as cargo reports it or once
/// symbolic links are resolved.
fn is_under(package: &Package, reported: &Path, real: &Path) -> bool {
    package.reported.starts_with(reported) || package.dir.starts_with(real)
}

/// Every workspace package under `crates/`, at any depth. The layering and
/// registration checks both start from this list, so a new crate cannot
/// escape them by being left out of a hand-written list.
fn workspace_crates() -> Vec<Package> {
    let root = workspace_root();
    let (reported, real) = (root.join("crates"), canonical(&root.join("crates")));
    let found: Vec<Package> = workspace(&root)
        .packages
        .into_iter()
        .filter(|package| is_under(package, &reported, &real))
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

/// Directories under `dir`, at any depth, that hold a `Cargo.toml`, and any
/// symbolic links, which are reported rather than followed. Only the build
/// output directory is skipped.
fn manifest_dirs(dir: &Path, skip: &Path, found: &mut Vec<PathBuf>, links: &mut Vec<PathBuf>) {
    if dir.join("Cargo.toml").is_file() {
        found.push(canonical(dir));
    }
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("directory entry").path();
        let kind = std::fs::symlink_metadata(&path)
            .unwrap_or_else(|e| panic!("inspect {}: {e}", path.display()))
            .file_type();
        if kind.is_symlink() {
            links.push(path);
        } else if kind.is_dir() && canonical(&path) != skip {
            manifest_dirs(&path, skip, found, links);
        }
    }
}

/// Path dependencies of the given packages that are not the workspace
/// package of the same name: an excluded or outside package could otherwise
/// carry a forbidden dependency past the name-based layering check.
fn foreign_path_dependencies(checked: &[Package], all: &[Package]) -> Vec<String> {
    let members: BTreeSet<(&str, &Path)> = all
        .iter()
        .map(|package| (package.name.as_str(), package.dir.as_path()))
        .collect();
    checked
        .iter()
        .flat_map(|package| {
            package
                .path_deps
                .iter()
                .filter(|(name, dir)| !members.contains(&(name.as_str(), dir.as_path())))
                .map(move |(name, dir)| format!("{} -> {name} at {}", package.name, dir.display()))
        })
        .collect()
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
/// left out of `cargo metadata`, and so of the checks above. A symbolic link
/// could hide one, so links under `crates/` are refused.
#[test]
fn every_manifest_under_crates_is_a_workspace_member() {
    let root = workspace_root();
    let members: BTreeSet<PathBuf> = workspace_crates()
        .into_iter()
        .map(|package| package.dir)
        .collect();
    let (mut found, mut links) = (Vec::new(), Vec::new());
    manifest_dirs(
        &root.join("crates"),
        &workspace(&root).target_dir,
        &mut found,
        &mut links,
    );
    assert!(links.is_empty(), "symbolic links under crates/: {links:?}");
    let strays: Vec<&PathBuf> = found.iter().filter(|dir| !members.contains(*dir)).collect();
    assert!(
        strays.is_empty(),
        "manifests under crates/ that are not workspace members: {strays:?}"
    );
}

/// Every normal path dependency of a crate must be the workspace package of
/// that name in that directory. The lock-file test below catches the same
/// packages by every route; this one names the crate that brings one in.
#[test]
fn path_dependencies_are_workspace_packages() {
    let all = workspace(&workspace_root()).packages;
    let foreign = foreign_path_dependencies(&workspace_crates(), &all);
    assert!(
        foreign.is_empty(),
        "path dependencies on packages outside the workspace: {foreign:?}"
    );
}

/// A local path package outside the workspace would be out of reach of the
/// checks above, whichever dependency kind, package or `[patch]` entry brings
/// it in, so each one that `Cargo.lock` records must be a workspace member.
#[test]
fn every_local_package_is_a_workspace_member() {
    let root = workspace_root();
    let outside = local_packages_outside(&root, &workspace(&root).packages);
    assert!(
        outside.is_empty(),
        "local packages in Cargo.lock that are not workspace members: {outside:?}"
    );
}

/// Workspace packages belong under `crates/` or `examples/`; one elsewhere
/// would need no rule.
#[test]
fn every_workspace_package_is_under_crates_or_examples() {
    let root = workspace_root();
    let places: Vec<(PathBuf, PathBuf)> = ["crates", "examples"]
        .into_iter()
        .map(|dir| (root.join(dir), canonical(&root.join(dir))))
        .collect();
    let elsewhere: Vec<String> = workspace(&root)
        .packages
        .into_iter()
        .filter(|package| {
            !places
                .iter()
                .any(|(reported, real)| is_under(package, reported, real))
        })
        .map(|package| package.name)
        .collect();
    assert!(
        elsewhere.is_empty(),
        "workspace packages outside crates/ and examples/: {elsewhere:?}"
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

/// Removes the throwaway workspace when the test ends, even on a panic.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds a throwaway workspace whose manifests use the dependency forms
/// below, and requires each internal normal dependency to be found, including
/// in a nested member and on a member without the `neuradix-` prefix, while
/// dev and build dependencies are not. A path dependency on an excluded
/// package must be reported as foreign, and the lock file must show it as a
/// local package outside the workspace.
#[test]
fn every_normal_dependency_form_is_read() {
    let temp =
        TempDir(std::env::temp_dir().join(format!("neuradix-architecture-{}", std::process::id())));
    let root = temp.0.clone();
    let _ = std::fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create directory");
        std::fs::write(&path, text).expect("write file");
    };
    write(
        "Cargo.toml",
        r#"[workspace]
resolver = "3"
members = ["a", "deep/nested/b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "u"]
exclude = ["vendor/shim"]

[workspace.dependencies]
clock = { path = "j", package = "neuradix-j" }
neuradix-l = { path = "l" }
"#,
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
        ("j", "neuradix-j"),
        ("k", "neuradix-k"),
        ("l", "neuradix-l"),
        ("u", "nrx-util"),
        ("vendor/shim", "shim"),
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
clock = { workspace = true }
neuradix-k = { path = "../k", optional = true }
neuradix-l = { workspace = true }
nrx-util = { path = "../u" }
shim = { path = "../vendor/shim" }

[features]
extra = ["dep:neuradix-k"]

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
    let packages = workspace(&root).packages;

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
        "neuradix-j",
        "neuradix-k",
        "neuradix-l",
        "nrx-util",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(a.internal, expected);
    assert!(
        packages.iter().any(|package| package.name == "neuradix-b"),
        "the nested member is listed"
    );
    let foreign = foreign_path_dependencies(std::slice::from_ref(a), &packages);
    assert_eq!(
        foreign.len(),
        1,
        "only the excluded package is foreign: {foreign:?}"
    );
    assert!(
        foreign[0].starts_with("neuradix-a -> shim at "),
        "{foreign:?}"
    );
    let lock = Command::new(env!("CARGO"))
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .expect("run cargo generate-lockfile");
    assert!(
        lock.status.success(),
        "cargo generate-lockfile failed: {}",
        String::from_utf8_lossy(&lock.stderr)
    );
    assert_eq!(
        local_packages_outside(&root, &packages),
        ["shim 0.0.0"],
        "only the excluded package is local and outside"
    );
}

/// WP-A08 (M02.06): no workspace package, examples included, depends on
/// `neuradix-actuator-binding` as a normal, dev or build dependency, whatever
/// its target or name, unless `ACTUATOR_BINDING_USERS` lists it.
#[test]
fn only_listed_packages_use_the_actuator_binding_crate() {
    let metadata = metadata(&workspace_root());
    let packages = metadata["packages"].as_array().expect("packages");
    assert!(
        packages
            .iter()
            .any(|package| package["name"] == "neuradix-actuator-binding"),
        "cargo metadata lists no neuradix-actuator-binding"
    );
    for package in packages {
        let name = package["name"].as_str().expect("package name");
        let uses = package["dependencies"]
            .as_array()
            .expect("dependencies")
            .iter()
            .any(|dependency| dependency["name"] == "neuradix-actuator-binding");
        assert!(
            !uses || ACTUATOR_BINDING_USERS.contains(&name),
            "`{name}` must not depend on `neuradix-actuator-binding` (listed users: {ACTUATOR_BINDING_USERS:?})"
        );
    }
}

/// WP-A08 (M02.06): through the rules, at any depth, the simulation,
/// recording, runtime and studio crates reach neither `neuradix-safety` nor
/// `neuradix-actuator-binding`, so they can hold no actuator adapter or
/// binding. The CLI, which hosts the replay commands, and example packages may
/// use `neuradix-safety`; its mode and reservation checks cover them.
#[test]
fn simulation_recording_and_runtime_cannot_reach_actuator_authority() {
    for start in [
        "neuradix-sim",
        "neuradix-record",
        "neuradix-runtime",
        "neuradix-studio",
    ] {
        let mut reach = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(name) = pending.pop() {
            for dependency in allowed(name) {
                if reach.insert(dependency) {
                    pending.push(dependency);
                }
            }
        }
        for forbidden in ["neuradix-safety", "neuradix-actuator-binding"] {
            assert!(
                !reach.contains(forbidden),
                "`{start}` may reach `{forbidden}` through {reach:?}"
            );
        }
    }
}
