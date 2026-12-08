#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the documented Python example against its C counterpart."""

import os
import subprocess
import sys
from pathlib import Path

import pyrmathunitary as unitary
from test_replay import equal

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, source: str) -> str:
    """Extract the marked text block with the same line rules as the C gate."""
    marker = False
    block = False
    lines = []
    for line in (ROOT / document).read_text().splitlines():
        if line == f"<!-- expected output of {source} -->":
            marker = True
            continue
        if marker and line == "```text":
            block, marker = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    equal(bool(lines), expected=True)
    return "\n".join(lines) + "\n"


def test_example_matches_documents() -> None:
    """Given the example, when run, then Python and C documented output matches."""
    expected = expected_output("docs/python.md", "python/examples/example.py")
    equal(expected, expected_output("docs/c-api.md", "capi/examples/example.c"))
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        env=os.environ.copy(),
        check=False,
        timeout=10,
    )
    equal(result.returncode, 0)
    equal(result.stderr, b"")
    equal(result.stdout.decode(), expected)


def test_document_covers_api() -> None:
    """Given the Python guide, when checked, then every API and section is named."""
    text = (ROOT / "docs/python.md").read_text()
    sections = (
        "Status",
        "Two layers: pyo3 and ctypes",
        "Install",
        "Call overhead: ctypes and pyo3",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    )
    for section in sections:
        equal(f"## {section}\n" in text, expected=True)
    api = text.split("## API\n", 1)[1].split("\nEntries use", 1)[0]
    for name in vars(unitary)["__all__"]:
        equal(f"`{name}`" in text, expected=True)
        if name.islower() and name != "__version__":
            equal(f"`{name}`" in api, expected=True)
            base = name.removesuffix("_f32")
            equal(f"`rm_unitary_{base}`" in api, expected=True)
