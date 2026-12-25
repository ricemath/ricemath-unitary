#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay native gates and verify documented outputs and input errors."""

import os
import struct
from pathlib import Path

import pyrmathunitary as unitary
import pytest


def equal(actual: object, expected: object) -> None:
    """Compare observable values without disabling assertion lint rules."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_replay() -> None:
    """Given native R lines, both precisions return identical codes and bits."""
    path = os.environ.get("RICEMATH_UNITARY_RESULTS")
    if not path:
        pytest.fail("RICEMATH_UNITARY_RESULTS must name the native replay file")
    functions = {
        "rx",
        "ry",
        "rz",
        "u3",
        "canonical_gate",
        "kron",
        "zyz_angles",
        "u3_angles",
        "zxz_angles",
    }
    seen = set()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, row, arguments, code, expected, field = line.split("\t")
        if name not in functions:
            continue
        function = getattr(unitary, name + ("_f32" if precision == "f32" else ""))
        seen.add((name, precision))
        values = [
            struct.unpack("<d", bytes.fromhex(x)[::-1])[0] for x in arguments.split(",")
        ]
        if name in {"kron", "zyz_angles", "u3_angles", "zxz_angles"}:
            entries = [complex(*values[i : i + 2]) for i in range(0, len(values), 2)]
            values = [
                tuple(tuple(entries[i + j : i + j + 2]) for j in (0, 2))
                for i in range(0, len(entries), 4)
            ]
        if int(code):
            with pytest.raises(unitary.UnitaryError) as caught:
                function(*values)
            equal((caught.value.code, caught.value.name), (int(code), field))
            continue
        result = function(*values)
        flat = (
            tuple(vars(result).values())
            if isinstance(result, unitary.EulerAngles)
            else tuple(v for r in result for z in r for v in (z.real, z.imag))
        )
        equal(
            (row, ",".join(struct.pack("<d", v)[::-1].hex() for v in flat)),
            (row, expected),
        )
    equal(
        seen, {(name, precision) for name in functions for precision in ("f64", "f32")}
    )


def test_example_and_errors() -> None:
    """Given documented or invalid angles, preserve output and native details."""
    matrix = unitary.rx(0.5)
    actual = "rx: " + " ".join(f"{v:.17g}" for z in matrix[0] for v in (z.real, z.imag))
    lines = Path("docs/c-api.md").read_text().splitlines()
    equal(actual, next(x for x in lines if x.startswith("rx:")))
    for suffix in ("", "_f32"):
        with pytest.raises(unitary.InvalidInputError) as caught:
            getattr(unitary, "rx" + suffix)(float("nan"))
        error = caught.value
        equal((error.code, error.position, error.name), (257, 0, "theta"))
        equal((error.status, error.status_name), (1, "invalid_input"))
        equal(error.reason, "must be finite")
        with pytest.raises(unitary.InvalidInputError, match="phi") as caught:
            getattr(unitary, "u3" + suffix)(0.0, float("inf"), 0.0)
        equal(
            (caught.value.code, caught.value.position, caught.value.name),
            (513, 1, "phi"),
        )
        equal(caught.value.reason, "must be finite")
        with pytest.raises(ValueError, match="shape"):
            getattr(unitary, "zyz_angles" + suffix)(((0,) * 3,) * 3)


@pytest.mark.parametrize("value", [None, 0, [0, 0], [[0, 0], [0]], []])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_matrix_shape(value: object, suffix: str) -> None:
    """Given malformed rows, reject their shape before entering the native function."""
    with pytest.raises(ValueError, match="shape"):
        getattr(unitary, "zyz_angles" + suffix)(value)
