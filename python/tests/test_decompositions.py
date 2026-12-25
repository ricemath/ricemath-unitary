#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay decomposition, invariant, and slice results through both precisions."""

import os
import struct
from dataclasses import fields, is_dataclass
from pathlib import Path

import pyrmathunitary as unitary
import pytest
from test_gates import equal

MATRICES = {
    "special_unitary",
    "magic_basis",
    "from_magic_basis",
    "symmetric_unitary_eigen",
    "weyl_coordinates",
    "makhlin_invariants",
    "kak_decompose",
    "kron_factor",
}
SLICES = {
    "unitarity_defect",
    "trace_overlap",
    "process_fidelity",
    "average_gate_fidelity",
    "average_gate_infidelity",
    "frobenius_distance",
    "phase_invariant_distance",
}
FUNCTIONS = MATRICES | SLICES | {"weyl_chamber", "makhlin_from_weyl"}


def flatten(value: object) -> list[float]:
    """Flatten public values in the documented native result order."""
    if isinstance(value, complex):
        return [value.real, value.imag]
    if isinstance(value, (int, float)):
        return [float(value)]
    if is_dataclass(value):
        return [
            v for field in fields(value) for v in flatten(getattr(value, field.name))
        ]
    return [v for item in value for v in flatten(item)]


def arguments_for(name: str, values: list[float]) -> tuple:
    """Decode row-major matrices or the documented dimension and slice split."""
    if name in {"weyl_chamber", "makhlin_from_weyl"}:
        return (values,)
    offset = 2 if name in SLICES else 0
    entries = [complex(*values[i : i + 2]) for i in range(offset, len(values), 2)]
    if name in MATRICES:
        return (tuple(tuple(entries[i : i + 4]) for i in range(0, 16, 4)),)
    d, length = map(int, values[:2])
    return (
        (d, entries[:length])
        if name == "unitarity_defect"
        else (d, entries[:length], entries[length:])
    )


def test_replay() -> None:
    """Given every new-function R line, when called, then code and bits match."""
    path = os.environ.get("RICEMATH_UNITARY_RESULTS")
    if not path:
        pytest.fail("RICEMATH_UNITARY_RESULTS must name the native replay file")
    seen = set()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, row, arguments, code, expected, field = line.split("\t")
        if name not in FUNCTIONS:
            continue
        seen.add((name, precision))
        function = getattr(unitary, name + ("_f32" if precision == "f32" else ""))
        values = [
            struct.unpack("<d", bytes.fromhex(x)[::-1])[0] for x in arguments.split(",")
        ]
        args = arguments_for(name, values)
        if int(code):
            with pytest.raises(unitary.UnitaryError) as caught:
                function(*args)
            equal(
                (row, caught.value.code, caught.value.name or "-"),
                (row, int(code), field),
            )
            continue
        result = function(*args)
        flat = flatten(result)
        if name == "weyl_chamber":
            # The ABI includes all ten move slots; public values expose used moves only.
            flat = flat[:-1] + [0.0] * (3 * (10 - result.count)) + [float(result.count)]
        equal(
            (row, ",".join(struct.pack("<d", v)[::-1].hex() for v in flat)),
            (row, expected),
        )
    equal(
        seen, {(name, precision) for name in FUNCTIONS for precision in ("f64", "f32")}
    )


def test_example() -> None:
    """Given C example inputs, when formatted, then the five output lines match."""
    gate = unitary.canonical_gate(0.1, 0.2, 0.3)
    kak = unitary.kak_decompose(gate)
    u = [z for row in unitary.rx(0.5) for z in row]
    v = [z for row in unitary.ry(0.5) for z in row]
    outputs = {
        "weyl:": (unitary.weyl_coordinates(gate), ".17g"),
        "kak:": ((kak.phase, *kak.c), ".17g"),
        "process fidelity:": ((unitary.process_fidelity(2, u, v),), ".17g"),
        "weyl f32:": (
            unitary.weyl_coordinates_f32(unitary.canonical_gate_f32(0.1, 0.2, 0.3)),
            ".9g",
        ),
    }
    lines = Path("docs/c-api.md").read_text().splitlines()
    for prefix, (values, fmt) in outputs.items():
        equal(
            prefix + " " + " ".join(format(x, fmt) for x in values),
            next(line for line in lines if line.startswith(prefix)),
        )
    with pytest.raises(unitary.InvalidInputError) as caught:
        unitary.process_fidelity(17, u, v)
    error = caught.value
    equal(
        f"error: {error.code} {error.status} {error.code >> 8} "
        f"{error.status_name} {error.name} {error.reason}",
        next(line for line in lines if line.startswith("error:")),
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid or non-product inputs, when called, then native errors survive."""
    gate = getattr(unitary, "canonical_gate" + suffix)(0.5, 0.25, 0.125)
    with pytest.raises(unitary.NoValueError) as caught:
        getattr(unitary, "kron_factor" + suffix)(gate)
    equal(caught.value.status, 2)
    u = [z for row in getattr(unitary, "rx" + suffix)(0.5) for z in row]
    for name, args, field in (
        ("makhlin_from_weyl", ([float("nan"), 0, 0],), "c"),
        ("trace_overlap", (2, u, u[:3]), "v"),
        ("unitarity_defect", (2, []), "u"),
    ):
        with pytest.raises(unitary.InvalidInputError) as caught:
            getattr(unitary, name + suffix)(*args)
        equal(caught.value.name, field)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "size"), [("weyl_chamber", 4), ("makhlin_from_weyl", 3)]
)
def test_vector_shape(suffix: str, name: str, size: int) -> None:
    """Given a wrong vector length, when called, then reject it before C reads it."""
    for length in (0, size - 1, size + 1):
        with pytest.raises(ValueError, match="vector length"):
            getattr(unitary, name + suffix)([0.0] * length)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_owned_results(suffix: str) -> None:
    """Given saved results, when later calls run, then their copied values persist."""
    gate = getattr(unitary, "canonical_gate" + suffix)(0.5, 0.25, 0.125)
    function = getattr(unitary, "kak_decompose" + suffix)
    saved = function(u=gate)
    before = flatten(saved)
    function(getattr(unitary, "canonical_gate" + suffix)(0.1, 0.2, 0.3))
    equal(flatten(saved), before)
