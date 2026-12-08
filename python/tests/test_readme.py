#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme of python/README.md, its example and the package metadata."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
SECTIONS = (
    "Install",
    "Example",
    "What you can calculate",
    "Errors and number types",
    "Accuracy",
    "Rust core",
    "Licence",
)


def example_blocks(text: str) -> tuple[str, str]:
    """Return the first python block of the text and the first text block after it."""
    match = re.search(r"^```python\n(.*?)^```\n.*?^```text\n(.*?)^```$", text, re.S | re.M)
    assert match, "no python block with a text output block after it"
    return match.group(1), match.group(2)


def test_readme_example_output() -> None:
    """Given the readme, when its example runs, then it prints the output block."""
    code, expected = example_blocks(README.read_text(encoding="utf-8"))
    result = subprocess.run(
        [sys.executable, "-c", code],
        cwd=ROOT,
        capture_output=True,
        env=os.environ.copy(),
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr.decode()
    assert result.stderr == b""
    assert result.stdout.decode() == expected


def test_readme_sections_and_links() -> None:
    """Given the readme, when read, then it has the sections in order and absolute links."""
    text = README.read_text(encoding="utf-8")
    assert text.splitlines()[0] == "# pyrmathunitary"
    assert "pip install pyrmathunitary\n" in text
    headings = [line[3:] for line in text.splitlines() if line.startswith("## ")]
    assert headings == list(SECTIONS)
    assert "`MIT OR Apache-2.0`" in text.split("## Licence\n", 1)[1]
    assert "https://crates.io/crates/ricemath-unitary" in text.split("## Rust core\n", 1)[1]
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    assert links
    for link in links:
        assert link.startswith("https://"), link
    for word in FORBIDDEN:
        assert word not in text, word


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are set."""
    raw = PYPROJECT.read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', raw, re.M)
    project = tomllib.loads(raw)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert "\n" not in project["description"]
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://"), key
    assert urls["Issues"] == "https://github.com/ricemath/ricemath-unitary/issues"


def test_python_guide_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a source build, and no line says not published."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = text.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathunitary" in install
    assert "maturin build" in install
    assert "not published" not in text
    assert "not yet published" not in text
