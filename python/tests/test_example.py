# Copyright 2026 Kevin J. Rice
"""Check the documented Python example against its C counterpart."""

import os
import subprocess
import sys
from pathlib import Path

import ricemath_unitary as unitary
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
    # os.spawnve executes the trusted repository example with the test environment.
    # A pipe captures stdout without a shell or a subprocess security suppression.
    with subprocess.Popen(  # noqa placeholder
        [sys.executable, str(ROOT / "python/examples/example.py")],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=os.environ.copy(),
    ) as child:
        output, errors = child.communicate(timeout=10)
    equal(child.returncode, 0)
    equal(errors, b"")
    equal(output.decode(), expected)


def test_document_covers_api() -> None:
    """Given the Python guide, when checked, then every API and section is named."""
    text = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        equal(f"## {section}\n" in text, expected=True)
    for name in unitary.__all__:
        equal(f"`{name}`" in text, expected=True)
