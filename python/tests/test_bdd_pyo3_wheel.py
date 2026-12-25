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


def variable(name: str) -> str:
    """Return a variable that tools/gate.sh sets, or fail with its name."""
    value = os.environ.get(name)
    if not value:
        pytest.fail(f"{name} must be set (tools/gate.sh, wheel step)")
    return value


def survey(mode: str, *, source: bool) -> list:
    """Import pyrmathunitary in a new process; source=True puts the repository package first."""
    env = {k: v for k, v in os.environ.items() if k != "PYTHONPATH"}
    env.pop("PYRMATHUNITARY_NO_PYO3", None)
    env["PYRMATHUNITARY_SURVEY"] = mode
    paths = [str(Path(__file__).resolve().parent)]
    if source:
        paths.insert(0, str(ROOT / "python"))
    env["PYTHONPATH"] = os.pathsep.join(paths)
    output = subprocess.run(
        [sys.executable, "-m", "pyo3_survey"],
        check=True,
        capture_output=True,
        text=True,
        env=env,
        cwd=Path(variable("RICEMATH_UNITARY_WHEEL")).parent,
        timeout=50,
    ).stdout
    return json.loads(output)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathunitary is imported, then _native_pyo3 is in use."""
    backend, names, native, _ = survey("installed", source=False)
    assert backend == "pyo3"
    assert native is not None
    assert "wheel-venv" in Path(native).parts
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd)$", native), native
    assert len([n for n in names if n.islower() and n != "__version__"]) == 110


def test_import_falls_back_to_the_ctypes_layer() -> None:
    """Given no importable _native_pyo3, when pyrmathunitary is imported, then ctypes is in use."""
    backend, names, native, _ = survey("none", source=True)
    assert backend == "ctypes"
    assert native is None
    assert len([n for n in names if n.islower() and n != "__version__"]) == 110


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
    assert re.fullmatch(r"pyrmathunitary-0\.1\.2-cp311-abi3-.+\.whl", wheel.name), (
        wheel.name
    )
    names = set(zipfile.ZipFile(wheel).namelist())
    assert [
        n
        for n in names
        if re.fullmatch(r"pyrmathunitary/_native_pyo3\.(abi3\.so|pyd)", n)
    ]
    for part in (
        "__init__.py",
        "_functions.py",
        "_native.py",
        "_records.py",
        "py.typed",
    ):
        assert f"pyrmathunitary/{part}" in names, part


def test_wheels_workflow_builds_with_maturin_and_does_not_publish() -> None:
    """Given wheels.yml, when read, then it builds the template platforms with one publish job."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    uses = re.findall(r"uses: (\S+)", text)
    assert all(re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", u) for u in uses), uses
    assert not [u for u in uses if u.startswith("ricemath/")]
    platforms = re.findall(r"- \{ name: (\S+), os: ([^,]+),", text)
    assert platforms == [
        ("linux-x86_64", "ubuntu-24.04"),
        ("linux-aarch64", "ubuntu-24.04-arm"),
        ("linux-i686", "ubuntu-24.04"),
        ("musllinux-x86_64", "ubuntu-24.04"),
        ("musllinux-aarch64", "ubuntu-24.04-arm"),
        ("macos-x86_64", "macos-15-intel"),
        ("macos-arm64", "macos-15"),
        ("windows-x64", "windows-2025"),
        ("windows-arm64", "windows-11-arm"),
    ]
    assert "secrets." not in text
    # The publish job (tag py-v*, PyPI trusted publishing) is the only job that may publish.
    build_lines = text.split("\n  publish:\n")[0].lower().splitlines()
    commands = [line for line in build_lines if not line.lstrip().startswith("#")]
    # The cargo flag --release is a build profile, not a release step.
    commands = [re.sub(r"--release\b", "", c) for c in commands]
    assert not [c for c in commands if re.search(r"publish|twine|pypi|release", c)], (
        commands
    )


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names the compiled module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text()
    assert "pyrmathunitary._native_pyo3" in text
    assert "The wheel uses the compiled pyo3 module" in text
    assert "## Call overhead: ctypes and pyo3" in text
