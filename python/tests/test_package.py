#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check typed exports, package version, and explicit library loading."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pyrmathunitary as unitary
from test_gates import equal


def test_exports() -> None:
    """Given public exports, the stub preserves names and callable parameters."""
    tree = ast.parse(Path("python/pyrmathunitary/__init__.pyi").read_text())
    names = {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}
    names.update(a.asname for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names)
    for node in tree.body:
        if isinstance(node, ast.ClassDef):
            names.add(node.name)
            fields = [n.target.id for n in node.body if isinstance(n, ast.AnnAssign)]
            equal(list(inspect.signature(getattr(unitary, node.name)).parameters), fields)
        if isinstance(node, ast.FunctionDef):
            names.add(node.name)
            equal(
                list(inspect.signature(getattr(unitary, node.name)).parameters),
                [a.arg for a in node.args.args],
            )
    equal(set(vars(unitary)["__all__"]) <= names, expected=True)
    equal(f'version = "{unitary.__version__}"' in Path("Cargo.toml").read_text(), expected=True)


def test_move_kind_values() -> None:
    """Given the public enum, preserve its names, values, and export identity."""
    equal(
        [(member.name, member.value) for member in unitary.MoveKind],
        [("NONE", 0), ("SHIFT", 1), ("SWAP", 2), ("FLIP", 3)],
    )
    equal(unitary.ChamberMove(unitary.MoveKind.SHIFT, 0, 1).kind, unitary.MoveKind.SHIFT)


def test_missing_library() -> None:
    """Given an explicit missing library, import fails with its named error."""
    env = dict(os.environ, RICEMATH_UNITARY_LIB="/missing/ricemath-unitary-library")
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathunitary"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    equal(result.returncode != 0, expected=True)
    for text in ("LibraryNotFoundError", "RICEMATH_UNITARY_LIB", "target/release"):
        equal(text in result.stderr, expected=True)
