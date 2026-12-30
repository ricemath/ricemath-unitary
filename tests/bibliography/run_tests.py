"""Tests of tools/bibliography.py: each failure of the check on a small sample repository.

Run with python3 -I tests/bibliography/run_tests.py (standard library only; under 1 second).
"""

import importlib.util
import tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
spec = importlib.util.spec_from_file_location("bibliography", TOOL)
assert spec is not None
assert spec.loader is not None
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

LIB = "pub mod m;\n"
SRC = """/// Adds.
pub fn plain(x: f64) -> f64 { x }

/// Adds, bulk.
pub fn plain_u(x: f64) -> f64 { x }

/// Paper formula.
pub fn paper(x: f64) -> f64 { x }

pub struct T;
impl T {
    /// A method.
    pub fn go(self) -> f64 { 1.0 }
}
"""
WORKS = """[a2000]
kind = "paper"
authors = ["A, B."]
title = "T"
year = 2000
checked = "no"
"""
FUNCS = """["plain"]
kind = "definition"
method = "docs/methods/m.md#plain"
refs = []

["plain_u"]
kind = "same-as"
of = "plain"

["paper"]
kind = "published"
method = "docs/methods/m.md#paper"
refs = [{work = "a2000", locator = "missing", read = "none", role = "formula"}]

["T::go"]
kind = "definition"
method = "docs/methods/m.md#t-go"
refs = []
"""
METHODS = "# m\n\n## plain\nx\n\n## paper\nx\n\n## T go\nx\n"


def make(root: Path, **over: str) -> None:
    """Write a small sample repository, with its generated files; `over` replaces a file text."""
    funcs = over.get("funcs", FUNCS)
    gaps = over.get("gaps", "paper\tno source read\n")
    first = over.get("first", "paper\n")
    methods = over.get("methods", METHODS)
    for d in ("src", "docs/bibliography", "docs/methods", "docs/pages", "spec"):
        (root / d).mkdir(parents=True, exist_ok=True)
    (root / "src/lib.rs").write_text(LIB)
    (root / "src/m.rs").write_text(SRC)
    (root / "docs/bibliography/works.toml").write_text(WORKS)
    (root / "docs/bibliography/functions.toml").write_text(funcs)
    (root / "docs/missing-citations.txt").write_text(gaps)
    (root / "docs/bibliography/first-gaps.txt").write_text(first)
    (root / "docs/methods/m.md").write_text(methods)
    (root / "README.md").write_text("# Sample\n\ntext\n")
    w, f, _, _ = bib.load(root)
    try:
        files = bib.generated(root, w, f, bib.public_functions(root))
    except KeyError:  # a sample with a bad ref: the check stops before it compares files
        return
    for path, text in files.items():
        path.write_text(text)


def errors_of(**over: str) -> str:
    """Make a sample repository with the given changes; return the errors of the check."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        make(root, **over)
        return "\n".join(bib.run_check(root))


def test_good_sample_passes() -> None:
    """Given a correct sample, the check finds nothing."""
    assert errors_of() == ""


def test_function_without_entry_is_named() -> None:
    """Given a public function with no entry, the check names it."""
    assert "T::go: no entry" in errors_of(funcs=FUNCS.split('["T::go"]', maxsplit=1)[0])


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Given a ref with read none and no gap line, the check fails."""
    assert "paper: not complete" in errors_of(gaps="")


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Given a gap name that is not in first-gaps.txt, the check fails."""
    assert "not in docs/bibliography/first-gaps.txt" in errors_of(first="")


def test_complete_function_in_gap_list_fails() -> None:
    """Given a complete function in the gap list, the check fails."""
    got = errors_of(gaps="paper\tx\nplain\tx\n", first="paper\nplain\n")
    assert "plain: is complete" in got


def test_name_not_in_src_fails() -> None:
    """Given an entry for a name that is not in src/, the check fails."""
    extra = '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#plain"\n'
    assert "'ghost'" in errors_of(funcs=FUNCS + extra)


def test_ref_to_unknown_work_fails() -> None:
    """Given a ref that names no work, the check fails."""
    assert "'zzz' that is not in works.toml" in errors_of(funcs=FUNCS.replace('"a2000"', '"zzz"'))


def test_missing_heading_fails() -> None:
    """Given a method heading that is missing, the check fails."""
    assert "heading #paper is missing" in errors_of(methods="# m\n\n## plain\nx\n\n## T go\nx\n")


def test_via_without_work_fails() -> None:
    """Given read via with no via key, the check fails."""
    bad = FUNCS.replace('locator = "missing", read = "none"', 'locator = "p 1", read = "via"')
    assert "read via needs via" in errors_of(funcs=bad, gaps="")


def test_direct_ref_without_locator_fails() -> None:
    """Given a direct ref with no locator, the check fails."""
    old = 'locator = "missing", read = "none"'
    bad = FUNCS.replace(old, 'locator = "missing", read = "direct"')
    assert "needs a locator" in errors_of(funcs=bad, gaps="")


def test_direct_ref_with_locator_is_complete() -> None:
    """Given a direct ref with a locator, the function is complete and needs no gap line."""
    good = FUNCS.replace('locator = "missing", read = "none"', 'locator = "eq 3", read = "direct"')
    assert errors_of(funcs=good, gaps="", first="") == ""


def test_generated_files_not_in_git_are_written_not_compared() -> None:
    """Given a changed works.bib, the check passes and writes the file again."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        make(root)
        (root / "docs/bibliography/works.bib").write_text("changed\n")
        assert "works.bib" not in "\n".join(bib.run_check(root))
        assert (root / "docs/bibliography/works.bib").read_text() != "changed\n"


def test_spec_read_may_not_say_more_than_register() -> None:
    """Given a spec read direct for a work that the register did not read, the check fails."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        make(root)
        (root / "spec/s.yaml").write_text(
            'citations:\n  - source: "A"\n    work: a2000\n    locator: "p 1"\n    read: direct\n')
        assert "says more than the register" in "\n".join(bib.run_check(root))


if __name__ == "__main__":
    failed = 0
    for fn_name, fn in sorted(globals().items()):
        if fn_name.startswith("test_"):
            try:
                fn()
            except AssertionError:
                failed += 1
                print(f"FAIL {fn_name}")
    print(f"tests/bibliography: {failed} failed" if failed else "tests/bibliography: all passed")
    raise SystemExit(1 if failed else 0)
