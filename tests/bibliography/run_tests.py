"""Tests of tools/bibliography.py: each failure of the check on a small sample repository.

Run with python3 -I tests/bibliography/run_tests.py (standard library only; under 1 second).
"""

import importlib.util
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
spec = importlib.util.spec_from_file_location("bibliography", TOOL)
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


def make(root: Path, funcs: str = FUNCS, gaps: str = "paper\tno source read\n",
         first: str = "paper\n", methods: str = METHODS, src: str = SRC, works: str = WORKS) -> None:
    """Write a small sample repository, with its generated files."""
    for d in ("src", "docs/bibliography", "docs/methods", "docs/pages", "spec"):
        (root / d).mkdir(parents=True, exist_ok=True)
    (root / "src/lib.rs").write_text(LIB)
    (root / "src/m.rs").write_text(src)
    (root / "docs/bibliography/works.toml").write_text(works)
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


class CheckTests(unittest.TestCase):
    """One test for each rule of the check."""

    def setUp(self) -> None:
        self.dir = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir, True)

    def errors(self) -> str:
        return "\n".join(bib.run_check(self.dir))

    def test_good_sample_passes(self) -> None:
        make(self.dir)
        self.assertEqual(self.errors(), "")

    def test_function_without_entry_is_named(self) -> None:
        make(self.dir, funcs=FUNCS.split('["T::go"]')[0])
        self.assertIn("T::go: no entry", self.errors())

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        make(self.dir, gaps="")
        self.assertIn("paper: not complete", self.errors())

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        make(self.dir, first="")
        self.assertIn("not in docs/bibliography/first-gaps.txt", self.errors())

    def test_complete_function_in_gap_list_fails(self) -> None:
        make(self.dir, gaps="paper\tx\nplain\tx\n", first="paper\nplain\n")
        self.assertIn("plain: is complete", self.errors())

    def test_name_not_in_src_fails(self) -> None:
        make(self.dir, funcs=FUNCS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#plain"\n')
        self.assertIn("'ghost'", self.errors())

    def test_ref_to_unknown_work_fails(self) -> None:
        make(self.dir, funcs=FUNCS.replace('"a2000"', '"zzz"'))
        self.assertIn("'zzz' that is not in works.toml", self.errors())

    def test_missing_heading_fails(self) -> None:
        make(self.dir, methods="# m\n\n## plain\nx\n\n## T go\nx\n")
        self.assertIn("heading #paper is missing", self.errors())

    def test_via_without_work_fails(self) -> None:
        bad = FUNCS.replace('locator = "missing", read = "none"', 'locator = "p 1", read = "via"')
        make(self.dir, funcs=bad, gaps="")
        self.assertIn("read via needs via", self.errors())

    def test_direct_ref_without_locator_fails(self) -> None:
        bad = FUNCS.replace('locator = "missing", read = "none"', 'locator = "missing", read = "direct"')
        make(self.dir, funcs=bad, gaps="")
        self.assertIn("needs a locator", self.errors())

    def test_direct_ref_with_locator_is_complete(self) -> None:
        good = FUNCS.replace('locator = "missing", read = "none"', 'locator = "eq 3", read = "direct"')
        make(self.dir, funcs=good, gaps="", first="")
        self.assertEqual(self.errors(), "")

    def test_generated_file_that_differs_fails(self) -> None:
        make(self.dir)
        (self.dir / "docs/bibliography/works.bib").write_text("changed\n")
        self.assertIn("works.bib: differs from the generated text", self.errors())

    def test_spec_read_may_not_say_more_than_register(self) -> None:
        make(self.dir)
        (self.dir / "spec/s.yaml").write_text(
            'citations:\n  - source: "A"\n    work: a2000\n    locator: "p 1"\n    read: direct\n')
        self.assertIn("says more than the register", self.errors())


if __name__ == "__main__":
    unittest.main()
