#!/usr/bin/env python3
"""Check the WP-A01 merged-state claim inventory against the repository.

Usage: check_claim_inventory.py INVENTORY.md [--self-test]

Every line between the inventory markers must be a `|`-delimited table row,
and the number of rows must match the inventory-rows marker. Every row must
name:

- at least one source path, each relative to the repository and tracked;
- examples that are runnable example packages (under examples/, with a bin
  target) or `package:example` targets, or the word "none";
- at least one `package:test` target, each present in `cargo metadata`;
- exactly one full 40-character merge commit. It must be a two-parent merge
  on the first-parent history of HEAD (so a merge into another branch is
  refused), its subject must read "Merge pull request #N" for a pull request
  the row names, and every other pull request the row names must have merged
  in that commit's history. Every pull-request link must point at its number;
- at least one tracked Markdown evidence document, with any anchor present,
  and at least one link to a GitHub Actions run;
- under "Not established", every Rust source file under its paths that holds
  in-crate unit tests or `compile_fail` doctests, because those are not
  separately named targets. Unit tests are detected by a `#[cfg(...)]`
  attribute that names `test`, or by a `#[test]`, `#[rstest]`, `#[test_case]`,
  `#[quickcheck]` or `#[wasm_bindgen_test]` attribute, plain or
  path-qualified; `compile_fail` doctests by a fence of three or more
  backticks or tildes whose info string names `compile_fail`, anywhere in the
  file. Files that a source pulls in with `#[path]` or a `doc = include_str!`
  attribute are scanned as part of it. Files in a package's tests/, examples/
  and benches/ directories belong to named targets or are their support files
  and fixtures, and are not counted; and
- a class: Implemented, optionally qualified as compiler-checked or
  independently interoperable, Hardware-demonstrated or Supported. The base
  states must still be defined in the register's evidence vocabulary.

The workspace counts in the counts marker must match `cargo metadata`, and
no package may fall outside crates/ and examples/.

A missing commit is a failure, never a skip: check out the full history
(actions/checkout with fetch-depth: 0). On a branch, keep main on the
first-parent line: a merge of main into the branch puts later main merges on
a second parent, and rows citing them then fail until the pull-request run.

--self-test applies mutations to the inventory text in memory and requires
each one to be rejected with its own expected problem, so that the check
cannot pass vacuously. It runs only when the check itself passes; otherwise
the run fails without it.
"""
import json
import os
import re
import subprocess
import sys

REPO_URL = "https://github.com/KevinBusuttil/neuradix-robotics-platform"
REGISTER = "docs/Neuradix_Capability_Status.md"
BEGIN = "<!-- inventory:begin -->"
END = "<!-- inventory:end -->"
COUNTS = re.compile(
    r"<!-- workspace-counts packages=(\d+) crates=(\d+) runnable-examples=(\d+) "
    r"cross-build-harnesses=(\d+) -->"
)
ROW_COUNT = re.compile(r"<!-- inventory-rows (\d+) -->")
BASE_STATES = ["Implemented", "Independently interoperable", "Hardware-demonstrated", "Supported"]
CLASSES = {
    "Implemented",
    "Implemented, compiler-checked",
    "Implemented, independently interoperable",
    "Hardware-demonstrated",
    "Supported",
}
COLUMNS = [
    "ID", "Claim", "WP", "PR and merge commit", "Paths", "Examples", "Tests",
    "Evidence", "Class", "Not established",
]
SHA = re.compile(r"`([0-9a-f]{7,40})`")
PR_LINK = re.compile(r"\[#(\d+)\]\(([^)]*)\)")
MERGE = re.compile(r"Merge pull request #(\d+) from ")
TICK = re.compile(r"`([^`]+)`")
LINK = re.compile(r"\]\(([^)\s]+)\)")
RUN_LINK = re.compile(r"\(" + re.escape(REPO_URL) + r"/actions/runs/\d+\)")
DELIMITER = re.compile(r"\|(\s*:?-{3,}:?\s*\|)+")
# Evidence that cargo runs but that has no target name of its own. Sources under
# a package's tests/, examples/ or benches/ directory are named targets.
UNIT_TEST = re.compile(
    r"^\s*#!?\[(?:cfg\([^\]\n]*\btest\b|(?:[\w:]+::)?(?:test|rstest|test_case|quickcheck|wasm_bindgen_test)\b)",
    re.MULTILINE)
COMPILE_FAIL = re.compile(r"(?:`{3,}|~{3,})[^\n`~]*\bcompile_fail\b")
# Files whose text a source pulls in: #[path = "..."] modules and doc = include_str!("...").
PULLED_IN = re.compile(r'#!?\[\s*(?:path\s*=\s*|doc\s*=\s*include_str!\(\s*)"([^"]+)"')
TARGET_DIRS = ("tests", "examples", "benches")


def run(args, root):
    return subprocess.run(args, cwd=root, capture_output=True, text=True)


def slug(heading):
    """GitHub's heading anchor: lower case, punctuation dropped, spaces to hyphens."""
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading).replace("`", "").replace("*", "")
    text = re.sub(r"[^\w\- ]", "", text.strip().lower(), flags=re.UNICODE)
    return text.replace(" ", "-")


def anchors(path):
    found, counts = set(), {}
    for line in open(path, encoding="utf-8"):
        heading = re.match(r"^#{1,6}\s+(.*?)\s*$", line)
        if heading:
            s = slug(heading.group(1))
            n = counts.get(s, 0)
            counts[s] = n + 1
            found.add(s if n == 0 else f"{s}-{n}")
        found.update(re.findall(r'<a\s+(?:id|name)="([^"]+)"', line))
    return found


def repository(root):
    """Facts about the repository that every check run shares."""
    out = run(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], root)
    if out.returncode != 0:
        sys.exit(f"cargo metadata failed:\n{out.stderr}")
    meta = json.loads(out.stdout)
    targets, runnable, unclassified, package_dirs = {}, set(), [], []
    crates = examples = harness = 0
    for package in meta["packages"]:
        rel = os.path.relpath(os.path.dirname(package["manifest_path"]), root)
        kinds = {k for t in package["targets"] for k in t["kind"]}
        package_dirs.append(rel)
        for target in package["targets"]:
            for kind in target["kind"]:
                targets.setdefault(package["name"], {}).setdefault(kind, set()).add(target["name"])
        if rel.startswith("crates" + os.sep):
            crates += 1
        elif rel.startswith("examples" + os.sep) and "bin" in kinds:
            examples += 1
            runnable.add(package["name"])
        elif rel.startswith("examples" + os.sep) and "lib" in kinds:
            harness += 1
        else:
            unclassified.append(package["name"])
    tracked = set(run(["git", "ls-files", "-z"], root).stdout.split("\0")) - {""}
    tracked_dirs = {os.path.dirname(p) for p in tracked}
    for d in list(tracked_dirs):
        while d:
            d = os.path.dirname(d)
            tracked_dirs.add(d)
    mainline = set(run(["git", "rev-list", "--first-parent", "HEAD"], root).stdout.split())
    merges = {}
    log = run(["git", "log", "--merges", "--format=%H%x00%s", "HEAD"], root).stdout
    for line in log.splitlines():
        sha, _, subject = line.partition("\0")
        found = MERGE.match(subject)
        if found:
            merges.setdefault(found.group(1), []).append(sha)
    unnamed = {}
    target_dirs = tuple(f"{d}/{t}/" for d in package_dirs for t in TARGET_DIRS)
    for path in sorted(tracked):
        if not path.endswith(".rs") or path.startswith(target_dirs):
            continue
        source = open(os.path.join(root, path), encoding="utf-8").read()
        for pulled in PULLED_IN.findall(source):
            extra = os.path.normpath(os.path.join(root, os.path.dirname(path), pulled))
            if os.path.isfile(extra):
                source += "\n" + open(extra, encoding="utf-8").read()
        kinds = [kind for kind, found in (("unit tests", UNIT_TEST), ("`compile_fail` doctests", COMPILE_FAIL))
                 if found.search(source)]
        if kinds:
            unnamed[path] = kinds
    register = open(os.path.join(root, REGISTER), encoding="utf-8").read()
    section = register.split("## Evidence vocabulary and limits", 1)[-1].split("\n## ", 1)[0]
    vocabulary = set(re.findall(r"\*\*([^*]+)\*\*", section))
    return {
        "root": root,
        "targets": targets,
        "runnable": runnable,
        "unclassified": unclassified,
        "counts": (len(meta["packages"]), crates, examples, harness),
        "tracked": tracked,
        "tracked_dirs": tracked_dirs,
        "unnamed": unnamed,
        "mainline": mainline,
        "merges": merges,
        "vocabulary": vocabulary,
    }


def parse(text):
    """Return (rows, problems). Rows are dicts keyed by COLUMNS."""
    if text.count(BEGIN) != 1 or text.count(END) != 1:
        return None, ["inventory markers missing or repeated"]
    body = text[text.index(BEGIN) + len(BEGIN):text.index(END)]
    lines = [line for line in body.splitlines() if line.strip()]
    problems = []
    for line in lines:
        if not (line.startswith("|") and line.rstrip().endswith("|")):
            problems.append(f"line between the inventory markers is not a '|'-delimited row: {line[:60]!r}")
    lines = [line for line in lines if line.startswith("|")]
    header = [c.strip() for c in lines[0].strip().strip("|").split("|")] if lines else []
    if header != COLUMNS:
        problems.append(f"table header is {header}, expected {COLUMNS}")
        return [], problems
    if len(lines) < 2 or not DELIMITER.fullmatch(lines[1].strip()):
        problems.append("the second table line is not a delimiter row")
        return [], problems
    rows = []
    for line in lines[2:]:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != len(COLUMNS):
            problems.append(f"row has {len(cells)} cells, expected {len(COLUMNS)}: {line[:60]!r}")
            continue
        rows.append(dict(zip(COLUMNS, cells)))
    return rows, problems


def check_commit(rid, row, repo, problems):
    root = repo["root"]
    cell = row["PR and merge commit"]
    shas = SHA.findall(cell)
    links = PR_LINK.findall(cell)
    named = [number for number, _ in links]
    for number, url in links:
        if url != f"{REPO_URL}/pull/{number}":
            problems.append(f"{rid}: link for PR #{number} points at {url}")
    if not named:
        problems.append(f"{rid}: no pull request is named")
    if len(shas) != 1 or len(shas[0]) != 40:
        problems.append(f"{rid}: needs exactly one full 40-character merge commit, found {shas}")
        return
    sha = shas[0]
    if run(["git", "cat-file", "-e", f"{sha}^{{commit}}"], root).returncode != 0:
        problems.append(f"{rid}: commit {sha} is not in this clone; check out the full history")
        return
    if sha not in repo["mainline"]:
        problems.append(f"{rid}: commit {sha[:10]} is not on the first-parent history of HEAD")
    parents = run(["git", "rev-list", "--parents", "-n", "1", sha], root).stdout.split()
    if len(parents) != 3:
        problems.append(f"{rid}: commit {sha[:10]} is not a two-parent merge")
    subject = run(["git", "log", "-1", "--format=%s", sha], root).stdout.strip()
    merged = MERGE.match(subject)
    if not merged or merged.group(1) not in named:
        problems.append(f"{rid}: commit {sha[:10]} is {subject!r}, not a merge of PR {named}")
        return
    for number in named:
        if number == merged.group(1):
            continue
        earlier = [m for m in repo["merges"].get(number, [])
                   if run(["git", "merge-base", "--is-ancestor", m, sha], root).returncode == 0]
        if not earlier:
            problems.append(f"{rid}: PR #{number} has no merge in the history of {sha[:10]}")


def check_path(rid, path, repo, problems):
    norm = os.path.normpath(path)
    if os.path.isabs(path) or norm == ".." or norm.startswith(".." + os.sep):
        problems.append(f"{rid}: path {path} is outside the repository")
    elif norm not in repo["tracked"] and norm not in repo["tracked_dirs"]:
        problems.append(f"{rid}: path {path} does not exist in the tracked tree")


def unnamed_sources(paths, repo):
    """Sources under the given paths whose unit tests or compile_fail doctests have no target name."""
    roots = [os.path.normpath(path) for path in paths]
    return [source for source in repo["unnamed"]
            if any(source == r or source.startswith(r + "/") for r in roots)]


def check_evidence(rid, row, base, repo, problems):
    root = repo["root"]
    documents = [link for link in LINK.findall(row["Evidence"]) if not re.match(r"^[a-z]+://", link)]
    if not documents:
        problems.append(f"{rid}: no evidence document is linked")
    for link in documents:
        target, _, anchor = link.partition("#")
        rel = os.path.relpath(os.path.normpath(os.path.join(base, target)), root)
        if rel not in repo["tracked"] or not rel.endswith(".md"):
            problems.append(f"{rid}: evidence document {target} is not a tracked Markdown file")
        elif anchor and anchor not in anchors(os.path.join(root, rel)):
            problems.append(f"{rid}: evidence document {target} has no anchor #{anchor}")
    if not RUN_LINK.search(row["Evidence"]):
        problems.append(f"{rid}: no CI run is cited")


def check(text, base, repo):
    """Return (problems, summary) for inventory text whose directory is base."""
    table, problems = parse(text)
    if table is None:
        return problems, {}
    if not table:
        problems.append("the inventory has no rows")
    stated_rows = ROW_COUNT.search(text)
    if not stated_rows:
        problems.append("inventory-rows marker missing")
    elif int(stated_rows.group(1)) != len(table):
        problems.append(f"inventory-rows states {stated_rows.group(1)}, the table has {len(table)}")
    missing = [s for s in BASE_STATES if s not in repo["vocabulary"]]
    if missing:
        problems.append(f"the register's evidence vocabulary no longer defines {missing}")
    seen = {"rows": 0, "paths": 0, "examples": 0, "tests": 0, "commits": 0, "documents": 0, "unnamed": 0,
            "distinct": set()}
    ids = set()
    for row in table:
        rid = row["ID"].strip("`*")
        seen["rows"] += 1
        if rid in ids:
            problems.append(f"{rid}: duplicate ID")
        ids.add(rid)
        check_commit(rid, row, repo, problems)
        seen["commits"] += 1
        seen["distinct"].update(SHA.findall(row["PR and merge commit"]))
        paths = TICK.findall(row["Paths"])
        if not paths:
            problems.append(f"{rid}: no source path is named")
        for path in paths:
            seen["paths"] += 1
            check_path(rid, path, repo, problems)
        for source in unnamed_sources(paths, repo):
            seen["unnamed"] += 1
            if f"`{source}`" not in row["Not established"]:
                kinds = " and ".join(repo["unnamed"][source])
                problems.append(f"{rid}: Not established does not name {source}, whose {kinds} are not a named target")
        examples = TICK.findall(row["Examples"])
        if not examples and row["Examples"] != "none":
            problems.append(f"{rid}: Examples must name targets or say none")
        for item in examples:
            seen["examples"] += 1
            package, _, name = item.partition(":")
            if not name:
                if package not in repo["runnable"]:
                    problems.append(f"{rid}: {item} is not a runnable example package")
            elif name not in repo["targets"].get(package, {}).get("example", set()):
                problems.append(f"{rid}: example target {item} does not exist")
        tests = TICK.findall(row["Tests"])
        if not tests:
            problems.append(f"{rid}: no cargo test target is named")
        for item in tests:
            seen["tests"] += 1
            package, _, name = item.partition(":")
            if not name:
                problems.append(f"{rid}: {item} is not a package:test target")
            elif name not in repo["targets"].get(package, {}).get("test", set()):
                problems.append(f"{rid}: test target {item} does not exist")
        seen["documents"] += len(LINK.findall(row["Evidence"]))
        check_evidence(rid, row, base, repo, problems)
        if row["Class"] not in CLASSES:
            problems.append(f"{rid}: class {row['Class']!r} is not an inventory class")
    if repo["unclassified"]:
        problems.append(f"packages outside crates/ and examples/, or with no bin or lib: {repo['unclassified']}")
    stated = COUNTS.search(text)
    if not stated:
        problems.append("workspace-counts marker missing")
    else:
        want = tuple(int(g) for g in stated.groups())
        if want != repo["counts"]:
            problems.append(f"workspace counts stated {want}, cargo metadata gives {repo['counts']}")
    return problems, seen


def self_test(text, base, repo):
    table, _ = parse(text)
    by_id = {row["ID"].strip("`*"): row for row in table}
    first = table[0]
    rid0 = first["ID"].strip("`*")
    sha0 = SHA.findall(first["PR and merge commit"])[0]
    pr0, url0 = PR_LINK.findall(first["PR and merge commit"])[0]
    path0 = TICK.findall(first["Paths"])[0]
    test0 = TICK.findall(first["Tests"])[0]
    doc0 = next(l for l in LINK.findall(first["Evidence"]) if not l.startswith("http"))
    run0 = RUN_LINK.search(first["Evidence"]).group(0)
    with_example = next(r for r in table if ":" in "".join(TICK.findall(r["Examples"])))
    example1 = next(e for e in TICK.findall(with_example["Examples"]) if ":" in e)
    with_package = next(r for r in table if any(":" not in e for e in TICK.findall(r["Examples"])))
    package1 = next(e for e in TICK.findall(with_package["Examples"]) if ":" not in e)
    with_unnamed, source1 = next(
        (r, s) for r in table for s in unnamed_sources(TICK.findall(r["Paths"]), repo)
        if f"`{s}`" in r["Not established"])
    stated = COUNTS.search(text).group(0)
    rows_marker = ROW_COUNT.search(text).group(0)
    start, stop = text.index(BEGIN) + len(BEGIN), text.index(END)
    head, body, tail = text[:start], text[start:stop], text[stop:]
    lines = body.split("\n")

    def row_line(row):
        return next(i for i, line in enumerate(lines) if line.startswith(f"| {row['ID']} |"))

    def in_row(row, old, new):
        """Replace old with new in one row only, so other text cannot absorb it."""
        i = row_line(row)
        if old not in lines[i]:
            return text
        changed = list(lines)
        changed[i] = lines[i].replace(old, new, 1)
        return head + "\n".join(changed) + tail

    def whole_row(row, new_line):
        changed = list(lines)
        changed[row_line(row)] = new_line
        return head + "\n".join(changed) + tail

    # A merge into a development branch that later reached main (PR #6), if the
    # inventory has a row naming it; otherwise any merge off the first-parent line.
    side_merge = next((m for number, ms in repo["merges"].items() for m in ms
                       if m not in repo["mainline"]), None)
    side_pr = next((n for n, ms in repo["merges"].items() if side_merge in ms), None)
    later = max((n for n, ms in repo["merges"].items() if any(m in repo["mainline"] for m in ms)),
                key=int)

    mutations = {
        "missing path": (in_row(first, f"`{path0}`", "`crates/does-not-exist`"),
                         "path crates/does-not-exist does not exist in the tracked tree"),
        "path outside the repository": (in_row(first, f"`{path0}`", "`../outside`"),
                                        "path ../outside is outside the repository"),
        "untracked path": (in_row(first, f"`{path0}`", "`target`"),
                           "path target does not exist in the tracked tree"),
        "no paths": (in_row(first, first["Paths"], "none"), f"{rid0}: no source path is named"),
        "missing test target": (in_row(first, f"`{test0}`", f"`{test0}_missing`"),
                                f"test target {test0}_missing does not exist"),
        "bare test package": (in_row(first, f"`{test0}`", f"`{test0.split(':')[0]}`"),
                              f"{test0.split(':')[0]} is not a package:test target"),
        "no tests": (in_row(first, first["Tests"], "none"), f"{rid0}: no cargo test target is named"),
        "missing example target": (in_row(with_example, f"`{example1}`", f"`{example1}_missing`"),
                                   f"example target {example1}_missing does not exist"),
        "non-example package": (in_row(with_package, f"`{package1}`", "`neuradix-cli`"),
                                "neuradix-cli is not a runnable example package"),
        "unknown commit": (in_row(first, sha0, "0" * 40), "is not in this clone"),
        "short commit": (in_row(first, sha0, sha0[:10]),
                         "needs exactly one full 40-character merge commit"),
        "PR not merged by the commit": (in_row(first, f"[#{pr0}]({url0})", f"[#99999]({REPO_URL}/pull/99999)"),
                                        "not a merge of PR ['99999']"),
        "wrong PR link": (in_row(first, f"[#{pr0}]({url0})", f"[#{pr0}]({REPO_URL}/pull/99999)"),
                          f"link for PR #{pr0} points at"),
        "named PR merged later": (in_row(first, f"[#{pr0}]({url0})",
                                         f"[#{pr0}]({url0}), [#{later}]({REPO_URL}/pull/{later})"),
                                  f"PR #{later} has no merge in the history of {sha0[:10]}"),
        "no evidence document": (in_row(first, f"]({doc0})", "]"), f"{rid0}: no evidence document is linked"),
        "missing evidence document": (in_row(first, f"]({doc0}", "](does-not-exist.md"),
                                      "evidence document does-not-exist.md is not a tracked Markdown file"),
        "evidence directory": (in_row(first, f"]({doc0}", "](."),
                               "evidence document . is not a tracked Markdown file"),
        "missing anchor": (in_row(first, f"]({doc0})", f"]({doc0}#no-such-heading)"),
                           "has no anchor #no-such-heading"),
        "no CI run": (in_row(first, run0, "(no run)"), f"{rid0}: no CI run is cited"),
        "unknown class": (in_row(first, f"| {first['Class']} |", "| Hardware-ready |"),
                          "class 'Hardware-ready' is not an inventory class"),
        "duplicate ID": (in_row(table[1], f"| {table[1]['ID']} |", f"| {first['ID']} |"),
                         f"{rid0}: duplicate ID"),
        "unnamed evidence not named": (
            in_row(with_unnamed, f"| {with_unnamed['Not established']} |",
                   f"| {with_unnamed['Not established'].replace(f'`{source1}`', source1)} |"),
            f"Not established does not name {source1}"),
        "extra cell": (in_row(first, f"| {first['Not established']} |", f"| {first['Not established']} | x |"),
                       "row has 11 cells"),
        "indented row": (whole_row(first, " " + lines[row_line(first)]),
                         "is not a '|'-delimited row"),
        "row count": (text.replace(rows_marker, f"<!-- inventory-rows {len(table) + 1} -->"),
                      "inventory-rows states"),
        "wrong count": (text.replace(stated, stated.replace("crates=", "crates=9", 1)),
                        "workspace counts stated"),
        "no rows": (head + "\n| " + " | ".join(COLUMNS) + " |\n|" + "---|" * len(COLUMNS) + "\n" + tail,
                    "the inventory has no rows"),
        "markers missing": (text.replace(BEGIN, ""), "inventory markers missing or repeated"),
    }
    if side_merge and side_pr:
        named_row = next((r for r in table if f"[#{side_pr}]" in r["PR and merge commit"]), None)
        if named_row is not None:
            row_sha = SHA.findall(named_row["PR and merge commit"])[0]
            mutations["merge into another branch"] = (
                in_row(named_row, row_sha, side_merge),
                f"commit {side_merge[:10]} is not on the first-parent history of HEAD")
    # One mutation of the register rather than the inventory.
    repos = {name: repo for name in mutations}
    mutations["register vocabulary changed"] = (text, "the register's evidence vocabulary no longer defines")
    repos["register vocabulary changed"] = dict(repo, vocabulary=repo["vocabulary"] - {"Supported"})
    failures = []
    for name, (mutated, expected) in mutations.items():
        if mutated == text and repos[name] is repo:
            failures.append(f"mutation {name!r} changed nothing")
            continue
        problems, _ = check(mutated, base, repos[name])
        if not problems:
            print(f"self-test {name}: ACCEPTED")
            failures.append(f"mutation {name!r} was accepted")
        elif not any(expected in problem for problem in problems):
            print(f"self-test {name}: rejected for another reason: {problems}")
            failures.append(f"mutation {name!r} was not rejected for {expected!r}")
        else:
            print(f"self-test {name}: rejected ({expected})")
    print(f"self-test: {len(mutations) - len(failures)} of {len(mutations)} mutations rejected for their reason")
    return failures


def main():
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--self-test"):
        sys.exit(__doc__)
    path = sys.argv[1]
    root = run(["git", "rev-parse", "--show-toplevel"], ".").stdout.strip() or "."
    text = open(path, encoding="utf-8").read()
    base = os.path.dirname(os.path.abspath(path))
    repo = repository(root)
    problems, seen = check(text, base, repo)
    for problem in problems:
        print(f"FAIL {problem}")
    if not problems:
        packages, crates, runnable, harness = repo["counts"]
        print(
            f"PASS {seen['rows']} rows: {seen['paths']} paths, {seen['examples']} examples, "
            f"{seen['tests']} tests, {seen['commits']} merge commits ({len(seen['distinct'])} distinct), "
            f"{seen['documents']} evidence links, "
            f"{seen['unnamed']} unnamed-evidence sources; "
            f"workspace {packages} packages: {crates} crates, {runnable} runnable examples, "
            f"{harness} cross-build harness"
        )
    if len(sys.argv) == 3:
        if problems:
            print("FAIL self-test not run: the check above failed")
        else:
            failures = self_test(text, base, repo)
            for failure in failures:
                print(f"FAIL {failure}")
            problems = failures
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
