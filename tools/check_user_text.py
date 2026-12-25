"""Gate check of the text that users read (standard library only): python3 -I tools/check_user_text.py.

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields (source, via, read, locator, note) of spec/*.yaml and the
doc comments (//! and ///) of src/*.rs. It fails, with file and line, on:

- `plan row` or `plan rows`;
- a task name: `UNITARY-` followed by a capital word, or four or more capital words joined by `-`;
- `Row ` or `task ` before a capital hyphenated word (a task name such as `KRON-FACTOR`).

It does not read cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/ or docs/sources/,
because names such as `RM-...-OK` are real COBOL names there. Code blocks are not read.
The key `row:` of a spec stays: no page shows it.

Work notes in docs/ that no page links to are listed in NOT_LINKED_WORK_NOTES, each with a reason.
Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in the scanned pages that no page links to: path -> reason. Empty: none is exempt;
# the one found (the release checklist) was corrected instead.
NOT_LINKED_WORK_NOTES = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
UNITARY_NAME = re.compile(r"\bUNITARY-[A-Z0-9]")
CAPS_NAME = re.compile(r"\b[A-Z][A-Z0-9]*(?:-[A-Z0-9]+){3,}\b")
ROW_OR_TASK = re.compile(r"\b(?:Row|task)\s+`?[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+`?")
CITE_KEY = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):\s*(.*)$")

SKIPPED_PREFIXES = ("docs/planning/", "docs/expansion/", "docs/sources/", "cobol/")

PAGE_GLOBS = ["README.md", "CHANGELOG.md", "*/README.md", "docs/*.md", "docs/pages/**/*",
              "docs/guide/**/*", "docs/validation/**/*"]


def problems(line):
    found = []
    if PLAN_ROW.search(line):
        found.append("`plan row` in user text")
    if UNITARY_NAME.search(line) or CAPS_NAME.search(line):
        found.append("task name in user text")
    if ROW_OR_TASK.search(line):
        found.append("`Row` or `task` before a task name")
    return found


def scan_lines(path, lines, out):
    fence = False
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        for text in problems(line):
            out.append(f"{path}:{number}: {text}: {line.strip()}")


def text_of_doc_comment(line):
    stripped = line.lstrip()
    for prefix in ("//!", "///"):
        if stripped.startswith(prefix):
            return stripped[len(prefix):]
    return None


def collect(root):
    files = set()
    for pattern in PAGE_GLOBS:
        for path in root.glob(pattern):
            if path.is_file() and path.suffix in {".md", ".html", ".txt", ".rst", ""}:
                files.add(path)
    return sorted(files)


def is_skipped(rel):
    if rel.startswith(SKIPPED_PREFIXES):
        return True
    return any(rel.startswith(d + "/") for d in NOT_LINKED_WORK_NOTES)


def scan_pages(root, out):
    for path in collect(root):
        rel = path.relative_to(root).as_posix()
        if not is_skipped(rel):
            scan_lines(rel, path.read_text(encoding="utf-8").splitlines(), out)


def scan_specs(root, out):
    for path in sorted(root.glob("spec/*.yaml")):
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            match = CITE_KEY.match(line)
            if match:
                for text in problems(match.group(2)):
                    out.append(f"{rel}:{number}: {text}: {line.strip()}")


def scan_sources(root, out):
    for path in sorted(root.glob("src/*.rs")):
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            text = text_of_doc_comment(line)
            if text is None:
                continue
            for problem in problems(text):
                out.append(f"{rel}:{number}: {problem}: {text.strip()}")


def check(root):
    out = []
    scan_pages(root, out)
    scan_specs(root, out)
    scan_sources(root, out)
    return out


def self_test():
    failures = []
    expect = {
        "see plan row QUANTUM-5": True,
        "the plan rows of the work": True,
        "Row `UNITARY-DISTANCES` writes this module": True,
        "task UNITARY-PAGES-SAY-WHAT": True,
        "the code of RM-ADD-OK in COBOL": False,
        "The specification is in spec/distance.yaml and the tests are in tests/distance.rs.": False,
        "Simplified Technical English, row by row": False,
    }
    for text, bad in expect.items():
        if bool(problems(text)) != bad:
            failures.append(f"self-test: {text!r} expected {'fail' if bad else 'pass'}")
    if not any("plan row" in p for p in problems("a plan row here")):
        failures.append("self-test: plan row not reported")
    if not any("task name" in p for p in problems("UNITARY-DISTANCES")):
        failures.append("self-test: task name not reported")
    return failures


def main(argv):
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(failure, file=sys.stderr)
        if failures:
            return 1
        print("check_user_text self-test: ok")
        return 0
    found = check(ROOT)
    for item in found:
        print(item, file=sys.stderr)
    if found:
        print(f"check_user_text: {len(found)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
