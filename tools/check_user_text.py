"""Gate check of the text that users read (standard library only).

Run: python3 -I tools/check_user_text.py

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
UNPUBLISHED_REGISTRY = re.compile(
    r"\b(?:not on|not yet on|not in)\b[^\n]*"
    r"\b(?:NuGet|nuget\.org|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
CITE_KEY = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):\s*(.*)$")

SKIPPED_PREFIXES = ("docs/planning/", "docs/expansion/", "docs/sources/", "cobol/")

PAGE_GLOBS = ["README.md", "CHANGELOG.md", "*/README.md", "docs/*.md", "docs/pages/**/*",
              "docs/guide/**/*", "docs/validation/**/*"]


def problems(line: str) -> list[str]:
    """Return the problem names found in one line of text."""
    found = []
    if PLAN_ROW.search(line):
        found.append("`plan row` in user text")
    if UNITARY_NAME.search(line) or CAPS_NAME.search(line):
        found.append("task name in user text")
    if ROW_OR_TASK.search(line):
        found.append("`Row` or `task` before a task name")
    if not line.lstrip().startswith("|") and UNPUBLISHED_REGISTRY.search(line):
        found.append("unpublished registry claim in user text")
    return found


def scan_lines(path: str, lines: list[str], out: list[str]) -> None:
    """Append a message to out for each problem in lines of a page."""
    fence = False
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        out.extend(f"{path}:{number}: {text}: {line.strip()}" for text in problems(line))


def text_of_doc_comment(line: str) -> str | None:
    """Return the text after a doc-comment marker, or None."""
    stripped = line.lstrip()
    for prefix in ("//!", "///"):
        if stripped.startswith(prefix):
            return stripped[len(prefix):]
    return None


def collect(root: pathlib.Path) -> list[pathlib.Path]:
    """List the page files that are read."""
    files = set()
    for pattern in PAGE_GLOBS:
        for path in root.glob(pattern):
            if path.is_file() and path.suffix in {".md", ".html", ".txt", ".rst", ""}:
                files.add(path)
    return sorted(files)


def is_skipped(rel: str) -> bool:
    """Tell whether a page path is left out of the scan."""
    if rel.startswith(SKIPPED_PREFIXES):
        return True
    return any(rel.startswith(d + "/") for d in NOT_LINKED_WORK_NOTES)


def scan_pages(root: pathlib.Path, out: list[str]) -> None:
    """Scan the pages of the repository."""
    for path in collect(root):
        rel = path.relative_to(root).as_posix()
        if not is_skipped(rel):
            scan_lines(rel, path.read_text(encoding="utf-8").splitlines(), out)


def scan_specs(root: pathlib.Path, out: list[str]) -> None:
    """Scan the citation fields of the spec files."""
    for path in sorted(root.glob("spec/*.yaml")):
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            match = CITE_KEY.match(line)
            if match:
                out.extend(
                    f"{rel}:{number}: {text}: {line.strip()}" for text in problems(match.group(2))
                )


def scan_sources(root: pathlib.Path, out: list[str]) -> None:
    """Scan the doc comments of the source files."""
    for path in sorted(root.glob("src/*.rs")):
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            text = text_of_doc_comment(line)
            if text is None:
                continue
            out.extend(f"{rel}:{number}: {problem}: {text.strip()}" for problem in problems(text))


def check(root: pathlib.Path) -> list[str]:
    """Return all problems found in the repository."""
    out = []
    scan_pages(root, out)
    scan_specs(root, out)
    scan_sources(root, out)
    return out


def self_test() -> list[str]:
    """Check that the rules fail and pass on the expected texts."""
    failures = []
    expect = {
        "see plan row QUANTUM-5": True,
        "the plan rows of the work": True,
        "Row `UNITARY-DISTANCES` writes this module": True,
        "task UNITARY-PAGES-SAY-WHAT": True,
        "the code of RM-ADD-OK in COBOL": False,
        "The specification is in spec/distance.yaml and the tests are in tests/distance.rs.": False,
        "Simplified Technical English, row by row": False,
        "The package is not on NuGet yet": True,
        "| FreeBSD | source package | not on PyPI yet |": False,
    }
    for text, bad in expect.items():
        if bool(problems(text)) != bad:
            failures.append(f"self-test: {text!r} expected {'fail' if bad else 'pass'}")
    page = "csharp/README.md"
    lines = [f"{page}:{number}: {problem}: The package is not on NuGet yet"
             for number, problem in enumerate(problems("The package is not on NuGet yet"), 1)]
    if not any(page in item and "unpublished registry claim" in item for item in lines):
        failures.append("self-test: unpublished registry claim must name its page")
    if not any("plan row" in p for p in problems("a plan row here")):
        failures.append("self-test: plan row not reported")
    if not any("task name" in p for p in problems("UNITARY-DISTANCES")):
        failures.append("self-test: task name not reported")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check."""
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
