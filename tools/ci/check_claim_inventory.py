#!/usr/bin/env python3
"""Check the WP-A01 merged-state claim inventory against the repository.

Usage: check_claim_inventory.py INVENTORY.md [--self-test]

Every row of the table between the inventory markers must name:

- source paths that exist,
- cargo example and test targets that exist in `cargo metadata`,
- a full 40-character merge commit that is an ancestor of HEAD and whose
  subject reads "Merge pull request #N" for one of the PRs the row names,
- at least one evidence document, and every one it links must exist, and
- an evidence class from the register's vocabulary.

The workspace counts in the counts marker must match `cargo metadata`.
A missing commit object is a failure, never a skip: check out the full
history (actions/checkout with fetch-depth: 0).

--self-test mutates copies of the inventory table and requires each mutation
to be rejected with its own expected problem, so that the check cannot pass
vacuously.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

BEGIN = "<!-- inventory:begin -->"
END = "<!-- inventory:end -->"
COUNTS = re.compile(
    r"<!-- workspace-counts crates=(\d+) runnable-examples=(\d+) cross-build-harnesses=(\d+) -->"
)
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
PR = re.compile(r"\[#(\d+)\]")
MERGE = re.compile(r"Merge pull request #(\d+) ")
TICK = re.compile(r"`([^`]+)`")
LINK = re.compile(r"\]\(([^)#\s]+)(?:#[^)]*)?\)")


def run(args, root):
    return subprocess.run(args, cwd=root, capture_output=True, text=True)


def workspace(root):
    out = run(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], root)
    if out.returncode != 0:
        sys.exit(f"cargo metadata failed:\n{out.stderr}")
    meta = json.loads(out.stdout)
    targets = {}
    crates = runnable = harness = 0
    for package in meta["packages"]:
        rel = os.path.relpath(os.path.dirname(package["manifest_path"]), root)
        kinds = {k for t in package["targets"] for k in t["kind"]}
        for target in package["targets"]:
            for kind in target["kind"]:
                targets.setdefault(package["name"], {}).setdefault(kind, set()).add(target["name"])
        if rel.startswith("crates/"):
            crates += 1
        elif rel.startswith("examples/"):
            if "bin" in kinds:
                runnable += 1
            elif "lib" in kinds:
                harness += 1
    return targets, (crates, runnable, harness)


def rows(text):
    if text.count(BEGIN) != 1 or text.count(END) != 1:
        return None, ["inventory markers missing or repeated"]
    body = text[text.index(BEGIN) + len(BEGIN):text.index(END)]
    lines = [l for l in body.strip().splitlines() if l.startswith("|")]
    problems = []
    header = [c.strip() for c in lines[0].strip("|").split("|")] if lines else []
    if header != COLUMNS:
        problems.append(f"table header is {header}, expected {COLUMNS}")
        return [], problems
    out = []
    for line in lines[2:]:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != len(COLUMNS):
            problems.append(f"row has {len(cells)} cells: {line[:60]}")
            continue
        out.append(dict(zip(COLUMNS, cells)))
    return out, problems


def check(path, root):
    text = open(path, encoding="utf-8").read()
    base = os.path.dirname(os.path.abspath(path))
    targets, counts = workspace(root)
    table, problems = rows(text)
    if table is None:
        return problems, {}
    if not table:
        problems.append("the inventory has no rows")
    seen = {"rows": 0, "paths": 0, "examples": 0, "tests": 0, "commits": 0, "documents": 0}
    ids = set()
    for row in table:
        rid = row["ID"].strip("`*")
        seen["rows"] += 1
        if rid in ids:
            problems.append(f"{rid}: duplicate ID")
        ids.add(rid)
        shas = SHA.findall(row["PR and merge commit"])
        if len(shas) != 1 or len(shas[0]) != 40:
            problems.append(f"{rid}: needs exactly one full 40-character merge commit, found {shas}")
        for sha in shas:
            seen["commits"] += 1
            if run(["git", "cat-file", "-e", f"{sha}^{{commit}}"], root).returncode != 0:
                problems.append(f"{rid}: commit {sha} is not in this clone; check out the full history")
            elif run(["git", "merge-base", "--is-ancestor", sha, "HEAD"], root).returncode != 0:
                problems.append(f"{rid}: commit {sha} is not an ancestor of HEAD")
            else:
                subject = run(["git", "log", "-1", "--format=%s", sha], root).stdout.strip()
                merged = MERGE.match(subject)
                named = PR.findall(row["PR and merge commit"])
                if not merged or merged.group(1) not in named:
                    problems.append(f"{rid}: commit {sha[:10]} is {subject!r}, not a merge of PR {named}")
        for p in TICK.findall(row["Paths"]):
            seen["paths"] += 1
            if not os.path.exists(os.path.join(root, p)):
                problems.append(f"{rid}: path {p} does not exist")
        for kind, column in (("example", "Examples"), ("test", "Tests")):
            for item in TICK.findall(row[column]):
                seen[column.lower()] += 1
                package, _, name = item.partition(":")
                available = targets.get(package, {})
                if not name:
                    if kind == "example" and "bin" in available:
                        continue
                    problems.append(f"{rid}: {item} is not a runnable example package")
                elif name not in available.get(kind, set()):
                    problems.append(f"{rid}: {kind} target {item} does not exist")
        documents = [link for link in LINK.findall(row["Evidence"]) if not link.startswith("http")]
        if not documents:
            problems.append(f"{rid}: no evidence document is linked")
        for link in documents:
            seen["documents"] += 1
            if not os.path.exists(os.path.normpath(os.path.join(base, link))):
                problems.append(f"{rid}: evidence document {link} does not exist")
        if row["Class"] not in CLASSES:
            problems.append(f"{rid}: class {row['Class']!r} is not in the register's vocabulary")
    stated = COUNTS.search(text)
    if not stated:
        problems.append("workspace-counts marker missing")
    else:
        want = tuple(int(g) for g in stated.groups())
        if want != counts:
            problems.append(f"workspace counts stated {want}, cargo metadata gives {counts}")
    seen["counts"] = counts
    return problems, seen


def self_test(path, root):
    text = open(path, encoding="utf-8").read()
    table, _ = rows(text)
    first = table[0]
    sha = SHA.findall(first["PR and merge commit"])[0]
    pr0 = PR.findall(first["PR and merge commit"])[0]
    path0 = TICK.findall(first["Paths"])[0]
    test0 = next(r for r in table if TICK.findall(r["Tests"]))
    test_item = TICK.findall(test0["Tests"])[0]
    stated = COUNTS.search(text).group(0)
    # Mutate the table only, so that the same text elsewhere cannot absorb a mutation.
    start, stop = text.index(BEGIN) + len(BEGIN), text.index(END)
    head, body, tail = text[:start], text[start:stop], text[stop:]

    def in_table(old, new):
        return head + body.replace(old, new, 1) + tail

    doc0 = LINK.findall(first["Evidence"])[0]
    # Each mutation must be rejected for its own reason, not for a side effect.
    mutations = {
        "missing path": (in_table(f"`{path0}`", "`crates/does-not-exist`"),
                         "path crates/does-not-exist does not exist"),
        "missing test target": (in_table(f"`{test_item}`", f"`{test_item}_missing`"),
                                f"test target {test_item}_missing does not exist"),
        "unknown commit": (in_table(sha, "0" * 40), "is not in this clone"),
        "short commit": (in_table(sha, sha[:10]), "needs exactly one full 40-character merge commit"),
        "PR not merged by the commit": (in_table(f"[#{pr0}]", "[#99999]"), "not a merge of PR ['99999']"),
        "no evidence document": (
            in_table(f"[{first['Evidence'].split('](')[0].lstrip('[')}]({doc0})", "no document"),
            "no evidence document is linked"),
        "wrong count": (text.replace(stated, stated.replace("crates=", "crates=9", 1)),
                        "workspace counts stated"),
        "unknown class": (in_table(f"| {first['Class']} |", "| Hardware-ready |"),
                          "class 'Hardware-ready' is not in the register's vocabulary"),
        "missing evidence document": (in_table(f"]({doc0}", "](does-not-exist.md"),
                                      "evidence document does-not-exist.md does not exist"),
        "no rows": (head + "\n| " + " | ".join(COLUMNS) + " |\n|" + "---|" * len(COLUMNS) + "\n" + tail,
                    "the inventory has no rows"),
    }
    failures = []
    for name, (mutated, expected) in mutations.items():
        if mutated == text:
            failures.append(f"mutation {name!r} changed nothing")
            continue
        with tempfile.NamedTemporaryFile("w", suffix=".md", dir=os.path.dirname(os.path.abspath(path)),
                                         delete=False, encoding="utf-8") as handle:
            handle.write(mutated)
        try:
            problems, _ = check(handle.name, root)
        finally:
            os.unlink(handle.name)
        if not problems:
            print(f"self-test {name}: ACCEPTED")
            failures.append(f"mutation {name!r} was accepted")
        elif not any(expected in problem for problem in problems):
            print(f"self-test {name}: rejected for another reason: {problems}")
            failures.append(f"mutation {name!r} was not rejected for {expected!r}")
        else:
            print(f"self-test {name}: rejected ({expected})")
    return failures


def main():
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--self-test"):
        sys.exit(__doc__)
    path = sys.argv[1]
    root = run(["git", "rev-parse", "--show-toplevel"], ".").stdout.strip() or "."
    problems, seen = check(path, root)
    for problem in problems:
        print(f"FAIL {problem}")
    if not problems:
        crates, runnable, harness = seen["counts"]
        print(
            f"PASS {seen['rows']} rows: {seen['paths']} paths, {seen['examples']} examples, "
            f"{seen['tests']} tests, {seen['commits']} merge commits, {seen['documents']} documents; "
            f"workspace {crates} crates, {runnable} runnable examples, {harness} cross-build harness"
        )
    if len(sys.argv) == 3:
        failures = self_test(path, root)
        for failure in failures:
            print(f"FAIL {failure}")
        problems = problems + failures
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
