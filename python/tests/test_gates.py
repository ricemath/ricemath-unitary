#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay native gate results and check input errors."""

import os
import struct
from dataclasses import astuple
from pathlib import Path

import pytest
import ricemath_unitary as unitary


def test_replay() -> None:
    """Given native R lines, both precisions return identical codes and bits."""
    path = os.environ.get("RICEMATH_UNITARY_RESULTS")
    assert path, "RICEMATH_UNITARY_RESULTS must name the native replay file"
    seen = set()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, row, arguments, code, expected, field = line.split("\t")
        function = getattr(unitary, name + ("_f32" if precision == "f32" else ""), None)
        if function is None:
            continue
        seen.add((name, precision))
        values = [struct.unpack("<d", bytes.fromhex(x)[::-1])[0] for x in arguments.split(",")]
        if name in {"kron", "zyz_angles", "u3_angles", "zxz_angles"}:
            entries = [complex(*values[i : i + 2]) for i in range(0, len(values), 2)]
            values = [
                tuple(tuple(entries[i + j : i + j + 2]) for j in (0, 2))
                for i in range(0, len(entries), 4)
            ]
        try:
            result = function(*values)
        except unitary.UnitaryError as error:
            assert (error.code, error.name) == (int(code), field), row
        else:
            assert int(code) == 0, row
            flat = (
                astuple(result)
                if isinstance(result, unitary.EulerAngles)
                else tuple(v for r in result for z in r for v in (z.real, z.imag))
            )
            assert ",".join(struct.pack("<d", v)[::-1].hex() for v in flat) == expected, row
    assert len(seen) == 18


def test_example_and_errors() -> None:
    """Given documented and invalid angles, preserve text and per-call details."""
    matrix = unitary.rx(0.5)
    actual = "rx: " + " ".join("%.17g" % v for z in matrix[0] for v in (z.real, z.imag))
    expected = next(
        x for x in Path("docs/c-api.md").read_text().splitlines() if x.startswith("rx:")
    )
    assert actual == expected
    for suffix in ("", "_f32"):
        with pytest.raises(unitary.InvalidInputError) as caught:
            getattr(unitary, "rx" + suffix)(float("nan"))
        error = caught.value
        assert (error.code, error.position, error.name) == (257, 0, "theta")
        assert error.status == 1
        assert error.status_name == "invalid_input"
        assert error.reason
        with pytest.raises(unitary.InvalidInputError, match="phi"):
            getattr(unitary, "u3" + suffix)(0.0, float("inf"), 0.0)
        with pytest.raises(ValueError, match="shape"):
            getattr(unitary, "zyz_angles" + suffix)(((0,) * 3,) * 3)
