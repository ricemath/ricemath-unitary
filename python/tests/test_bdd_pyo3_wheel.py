# Copyright 2026 Kevin J. Rice
"""Prove the scenarios of the pyo3 wheel row: one plain pytest test per scenario.

pytest-bdd is not a tool of this repository. tools/gate.sh runs this file in its wheel step, with
the venv Python of the installed wheel. It sets RICEMATH_UNITARY_WHEEL (the wheel file),
RICEMATH_UNITARY_PYO3 (the pyo3 library of the gate build) and RICEMATH_UNITARY_LIB (the C library).
"""

import json
import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]

# Print the backend, the public names with signatures, and the error classes of one import.
SURVEY = """
import inspect, json, os, sys
mode = os.environ["PYRMUNITARY_SURVEY"]
if mode == "none":
    sys.modules["pyrmunitary._native_pyo3"] = None
elif mode != "installed":
    import importlib.util
    spec = importlib.util.spec_from_file_location("pyrmunitary._native_pyo3", mode)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sys.modules["pyrmunitary._native_pyo3"] = module
import pyrmunitary as u
names = {}
for n in u.__all__:
    value = getattr(u, n)
    if n.islower() and callable(value):
        names[n] = str(inspect.signature(value))
    elif isinstance(value, type) and issubclass(value, BaseException):
        names[n] = [c.__name__ for c in value.__mro__]
    else:
        names[n] = type(value).__name__
native = sys.modules.get("pyrmunitary._native_pyo3")
print(json.dumps([u.BACKEND, names, getattr(native, "__file__", None), u.__version__]))
"""


def variable(name: str) -> str:
    """Return a variable that tools/gate.sh sets, or fail with its name."""
    value = os.environ.get(name)
    if not value:
        pytest.fail(f"{name} must be set (tools/gate.sh, wheel step)")
    return value


def survey(mode: str, *, source: bool) -> list:
    """Import pyrmunitary in a new process; source=True puts the repository package first."""
    env = {k: v for k, v in os.environ.items() if k != "PYTHONPATH"}
    env.pop("PYRMUNITARY_NO_PYO3", None)
    env["PYRMUNITARY_SURVEY"] = mode
    if source:
        env["PYTHONPATH"] = str(ROOT / "python")
    output = subprocess.run(
        [sys.executable, "-c", SURVEY],
        check=True,
        capture_output=True,
        text=True,
        env=env,
        cwd=Path(variable("RICEMATH_UNITARY_WHEEL")).parent,
        timeout=50,
    ).stdout
    return json.loads(output)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmunitary is imported, then _native_pyo3 is in use."""
    backend, names, native, _ = survey("installed", source=False)
    assert backend == "pyo3"
    assert native is not None
    assert "wheel-venv" in Path(native).parts
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd)$", native), native
    assert len([n for n in names if n.islower() and n != "__version__"]) == 52


def test_import_falls_back_to_the_ctypes_layer() -> None:
    """Given no importable _native_pyo3, when pyrmunitary is imported, then ctypes is in use."""
    backend, names, native, _ = survey("none", source=True)
    assert backend == "ctypes"
    assert native is None
    assert len([n for n in names if n.islower() and n != "__version__"]) == 52


def test_public_names_are_the_same_in_both_layers() -> None:
    """Given both layers, when public names are compared, then signatures and errors are equal."""
    ctypes_backend, ctypes_names, _, ctypes_version = survey("none", source=True)
    pyo3_backend, pyo3_names, _, pyo3_version = survey(
        variable("RICEMATH_UNITARY_PYO3"), source=True
    )
    _, installed_names, _, _ = survey("installed", source=False)
    assert (ctypes_backend, pyo3_backend) == ("ctypes", "pyo3")
    assert pyo3_names == ctypes_names
    assert installed_names == ctypes_names
    assert ctypes_names["InvalidInputError"][:3] == [
        "InvalidInputError",
        "UnitaryError",
        "ValueError",
    ]
    assert pyo3_version == ctypes_version


def test_wheel_holds_the_pyo3_module_and_the_ctypes_layer() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    wheel = Path(variable("RICEMATH_UNITARY_WHEEL"))
    assert re.fullmatch(r"pyrmunitary-0\.1\.0-cp311-abi3-.+\.whl", wheel.name), wheel.name
    names = set(zipfile.ZipFile(wheel).namelist())
    assert [n for n in names if re.fullmatch(r"pyrmunitary/_native_pyo3\.(abi3\.so|pyd)", n)]
    for part in ("__init__.py", "_functions.py", "_native.py", "_records.py", "py.typed"):
        assert f"pyrmunitary/{part}" in names, part


def test_wheels_workflow_builds_with_maturin_and_does_not_publish() -> None:
    """Given wheels.yml, when it is read, then maturin-action builds all platforms, no publish."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    uses = re.findall(r"uses: (\S+)", text)
    assert "PyO3/maturin-action@e83996d129638aa358a18fbd1dfb82f0b0fb5d3b" in uses
    assert all(re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", u) for u in uses), uses
    platforms = re.findall(r"- os: (\S+)\n\s+arch: (\S+)", text)
    assert platforms == [
        ("ubuntu-24.04", "x86_64"),
        ("ubuntu-24.04-arm", "aarch64"),
        ("macos-13", "x86_64"),
        ("macos-14", "arm64"),
        ("windows-2022", "AMD64"),
    ]
    assert "secrets." not in text
    commands = [line for line in text.lower().splitlines() if not line.lstrip().startswith("#")]
    assert not [c for c in commands if re.search(r"publish|twine|pypi|release", c)], commands


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names the compiled module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text()
    assert "pyrmunitary._native_pyo3" in text
    assert "The wheel uses the compiled pyo3 module" in text
    assert "## Call overhead: ctypes and pyo3" in text
