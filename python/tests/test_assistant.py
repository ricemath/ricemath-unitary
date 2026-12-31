# Copyright 2026 Kevin J. Rice
"""Check that the package carries the assistant file and that it equals the repository file."""

import importlib.resources
import json
from pathlib import Path

import pyrmathunitary as unitary
from test_gates import equal


def test_package_has_assistant_json() -> None:
    """Given the package, assistant.json opens and equals docs/assistant/functions.json."""
    text = importlib.resources.files("pyrmathunitary").joinpath("assistant.json").read_text("utf-8")
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    equal(text, source.read_text("utf-8"))
    names = [entry["function"] for entry in json.loads(text)["functions"]]
    equal(all(hasattr(unitary, name) for name in names), expected=True)
