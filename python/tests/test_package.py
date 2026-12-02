#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check package exports, native loading, and typed signatures."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import ricemath_unitary as unitary
from test_gates import equal


def test_exports() -> None:
    """Given the public exports, the stub exposes identical parameter names."""
    tree = ast.parse(Path("python/ricemath_unitary/__init__.pyi").read_text())
    definitions = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    assignments = {node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)}
    assignments.update(
        alias.asname
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    )
    for name in unitary.__all__:
        equal(name in definitions or name in assignments, expected=True)
        if isinstance(definitions.get(name), ast.FunctionDef):
            equal(
                list(inspect.signature(getattr(unitary, name)).parameters),
                [arg.arg for arg in definitions[name].args.args],
            )
    version = next(
        line.split('"')[1]
        for line in Path("Cargo.toml").read_text().splitlines()
        if line.startswith("version =")
    )
    equal(unitary.__version__, version)


def test_missing_library() -> None:
    """Given an explicit missing library, import fails with its named error."""
    env = dict(
        os.environ,
        RICEMATH_UNITARY_LIB=str(Path("target/python/missing-library").resolve()),
    )
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_unitary"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    equal(result.returncode != 0, expected=True)
    equal("LibraryNotFoundError" in result.stderr, expected=True)
    equal("RICEMATH_UNITARY_LIB" in result.stderr, expected=True)
    equal("target/release" in result.stderr, expected=True)
