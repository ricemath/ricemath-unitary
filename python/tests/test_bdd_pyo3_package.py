# Copyright 2026 Kevin J. Rice
"""Prove the scenarios of features/pyo3_package.feature: one test per scenario.

pytest-bdd is not a tool of this repository, so each scenario is a plain pytest test with its
Given / When / Then steps in the docstring. The gate builds the module and gives its path in
RICEMATH_UNITARY_PYO3 and the output of `cargo metadata` of the root in
RICEMATH_UNITARY_METADATA.
"""

import ast
import ctypes as ct
import importlib.util
import json
import os
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathunitary import _native as native

ROOT = Path(__file__).resolve().parents[2]
NATIVE = ROOT / "python" / "pyrmathunitary" / "_native.py"
# The private test hooks of the module; row (b) adds the public functions.
RAISE_STATUS, RAISE_CORE = "_raise_status", "_raise_core_error"
CLASSES = ("UnitaryError", "InvalidInputError", "NoValueError")
# Status codes: each kind 0 to 6 (6 is not a kind of the C library), alone and with a position.
CODES = [k + 256 * p for k in range(1, 7) for p in (0, 1, 3)]


def pyo3_module() -> ModuleType:
    """Load pyrmathunitary._native_pyo3 from the library that the gate built."""
    path = os.environ.get("RICEMATH_UNITARY_PYO3")
    if not path:
        pytest.fail(
            "RICEMATH_UNITARY_PYO3 must name the built pyo3 library (tools/gate.sh)"
        )
    spec = importlib.util.spec_from_file_location("pyrmathunitary._native_pyo3", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def ctypes_fields() -> dict[str, set[str]]:
    """Return the instance fields that each ctypes error class sets in __init__."""
    fields: dict[str, set[str]] = {}
    for node in ast.parse(NATIVE.read_text()).body:
        if isinstance(node, ast.ClassDef) and node.name in CLASSES:
            fields[node.name] = {
                n.attr
                for n in ast.walk(node)
                if isinstance(n, ast.Attribute)
                and isinstance(n.value, ast.Name)
                and n.value.id == "self"
                and isinstance(n.ctx, ast.Store)
            }
    return fields


def raised(base: type[Exception], function: object, *arguments: object) -> Exception:
    """Return the exception of class base (or a subclass) that a call raises."""
    with pytest.raises(base) as caught:
        function(*arguments)  # type: ignore[operator]
    return caught.value


def test_outside_root_workspace() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is excluded."""
    path = os.environ.get("RICEMATH_UNITARY_METADATA")
    if not path:
        pytest.fail(
            "RICEMATH_UNITARY_METADATA must name the cargo metadata output (tools/gate.sh)"
        )
    out = Path(path).read_text()
    members = json.loads(out)["workspace_members"]
    assert members
    assert not [m for m in members if "pyo3" in m]
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert "python/pyo3" in root["workspace"]["exclude"]


def test_manifest_pinned_and_linted() -> None:
    """Given python/pyo3/Cargo.toml, when parsed, then it is a pinned, linted cdylib."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    manifest = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text())
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2
    assert {"abi3-py311", "extension-module"} <= set(pyo3["features"])
    assert manifest["dependencies"]["ricemath-unitary"]["path"] == "../.."
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    lock = (ROOT / "python" / "pyo3" / "Cargo.lock").read_text()
    assert lock.count('name = "pyo3"\n') == 1


def test_error_classes_match() -> None:
    """Given the built module, when imported, then its error classes equal the ctypes classes."""
    module = pyo3_module()
    fields = ctypes_fields()
    assert set(fields) == set(CLASSES)
    for name in CLASSES:
        ours, theirs = getattr(module, name), getattr(native, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == "pyrmathunitary._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [
            b.__name__ for b in theirs.__bases__
        ]
    for code, name in (
        (1, "InvalidInputError"),
        (2, "NoValueError"),
        (5, "UnitaryError"),
    ):
        error = raised(
            module.UnitaryError, getattr(module, RAISE_STATUS), code, "u", "reason"
        )
        assert type(error).__name__ == name
        assert set(vars(error)) == fields["UnitaryError"]
        assert error.status == code  # type: ignore[attr-defined]


def test_each_status_maps_to_same_class() -> None:
    """Given each C status, when the pyo3 module raises it, then class and fields equal ctypes."""
    module = pyo3_module()
    for code in CODES:
        ours = raised(
            module.UnitaryError,
            getattr(module, RAISE_STATUS),
            code,
            "u",
            "must be unitary",
        )
        detail = native.Detail()
        detail.field = b"u"
        detail.reason = b"must be unitary"
        theirs = raised(native.UnitaryError, native.check, code, detail)
        assert type(ours).__name__ == type(theirs).__name__, code
        assert vars(ours) == vars(theirs), code
        assert str(ours) == str(theirs), code
        assert isinstance(ours, module.UnitaryError)
    for no_value, name, status in (
        (False, "InvalidInputError", 1),
        (True, "NoValueError", 2),
    ):
        error = raised(module.UnitaryError, getattr(module, RAISE_CORE), no_value)
        assert type(error).__name__ == name
        assert error.status == status  # type: ignore[attr-defined]
    assert ct.sizeof(native.Detail) > 0


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3/src, when compiled, then the root forbids unsafe and no numpy crate."""
    lib = (ROOT / "python" / "pyo3" / "src" / "lib.rs").read_text()
    assert "#![forbid(unsafe_code)]" in lib.splitlines()
    for path in (ROOT / "python" / "pyo3" / "src").rglob("*.rs"):
        assert "unsafe" not in path.read_text().replace("forbid(unsafe_code)", ""), path
    lock = (ROOT / "python" / "pyo3" / "Cargo.lock").read_text()
    assert "numpy" not in lock
