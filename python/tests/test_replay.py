#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay the complete native fixture stream through the public Python API."""

import os
import struct
from collections import Counter
from dataclasses import fields, is_dataclass
from pathlib import Path

import pyrmathunitary as unitary
import pytest
<<<<<<< HEAD
import ricemath_unitary as unitary
from ricemath_unitary import _native as native
=======
>>>>>>> origin/dev-001

ROW_COUNT = 738
FUNCTION_COUNT = 26
MOVE_COUNT = 10
FIELD_COUNT = 8

# Public callables and independent argument layouts, in the documented ABI order.
FUNCTIONS = {
    "average_gate_fidelity": (
        unitary.average_gate_fidelity,
        unitary.average_gate_fidelity_f32,
        "uv",
    ),
    "average_gate_infidelity": (
        unitary.average_gate_infidelity,
        unitary.average_gate_infidelity_f32,
        "uv",
    ),
    "canonical_gate": (unitary.canonical_gate, unitary.canonical_gate_f32, "scalars"),
    "frobenius_distance": (unitary.frobenius_distance, unitary.frobenius_distance_f32, "uv"),
    "from_magic_basis": (unitary.from_magic_basis, unitary.from_magic_basis_f32, "mat4"),
    "kak_decompose": (unitary.kak_decompose, unitary.kak_decompose_f32, "mat4"),
    "kron": (unitary.kron, unitary.kron_f32, "kron"),
    "kron_factor": (unitary.kron_factor, unitary.kron_factor_f32, "mat4"),
    "magic_basis": (unitary.magic_basis, unitary.magic_basis_f32, "mat4"),
    "makhlin_from_weyl": (unitary.makhlin_from_weyl, unitary.makhlin_from_weyl_f32, "vector"),
    "makhlin_invariants": (unitary.makhlin_invariants, unitary.makhlin_invariants_f32, "mat4"),
    "phase_invariant_distance": (
        unitary.phase_invariant_distance,
        unitary.phase_invariant_distance_f32,
        "uv",
    ),
    "process_fidelity": (unitary.process_fidelity, unitary.process_fidelity_f32, "uv"),
    "rx": (unitary.rx, unitary.rx_f32, "scalars"),
    "ry": (unitary.ry, unitary.ry_f32, "scalars"),
    "rz": (unitary.rz, unitary.rz_f32, "scalars"),
    "special_unitary": (unitary.special_unitary, unitary.special_unitary_f32, "mat4"),
    "symmetric_unitary_eigen": (
        unitary.symmetric_unitary_eigen,
        unitary.symmetric_unitary_eigen_f32,
        "mat4",
    ),
    "trace_overlap": (unitary.trace_overlap, unitary.trace_overlap_f32, "uv"),
    "u3": (unitary.u3, unitary.u3_f32, "scalars"),
    "u3_angles": (unitary.u3_angles, unitary.u3_angles_f32, "mat2"),
    "unitarity_defect": (unitary.unitarity_defect, unitary.unitarity_defect_f32, "u"),
    "weyl_chamber": (unitary.weyl_chamber, unitary.weyl_chamber_f32, "vector"),
    "weyl_coordinates": (unitary.weyl_coordinates, unitary.weyl_coordinates_f32, "mat4"),
    "zxz_angles": (unitary.zxz_angles, unitary.zxz_angles_f32, "mat2"),
    "zyz_angles": (unitary.zyz_angles, unitary.zyz_angles_f32, "mat2"),
}


def equal(actual: object, expected: object) -> None:
    """Raise a collectable difference without disabling assertion lint rules."""
    if actual != expected:
        message = f"{actual!r} != {expected!r}"
        raise AssertionError(message)


def fixture_rows() -> list[str]:
    """Read the required native stream and validate its framing and row count."""
    path = os.environ.get("RICEMATH_UNITARY_RESULTS")
    if not path:
        pytest.fail("RICEMATH_UNITARY_RESULTS must name the native replay file")
    lines = Path(path).read_text().splitlines()
    equal(bool(lines), expected=True)
    equal(lines[-1].startswith("END "), expected=True)
    rows = lines[:-1]
    equal(len(rows), int(lines[-1][4:]))
    equal(len(rows), ROW_COUNT)
    for line in rows:
        parts = line.split("\t")
        equal(len(parts), FIELD_COUNT)
        equal(parts[0], "R")
        equal(parts[1] in {"f64", "f32"}, expected=True)
    return rows


def arguments_for(layout: str, values: list[float]) -> tuple:
    """Decode scalar, vector, matrix, or dimension-and-slice arguments."""
    if layout == "scalars":
        return tuple(values)
    if layout == "vector":
        return (values,)
    offset = 2 if layout in {"u", "uv"} else 0
    entries = [complex(*values[i : i + 2]) for i in range(offset, len(values), 2)]
    if layout in {"u", "uv"}:
        dimension, length = map(int, values[:2])
        return (
            (dimension, entries[:length])
            if layout == "u"
            else (dimension, entries[:length], entries[length:])
        )
    size = 4 if layout == "mat4" else 2
    matrices = [
        tuple(tuple(entries[j : j + size]) for j in range(i, i + size * size, size))
        for i in range(0, len(entries), size * size)
    ]
    return tuple(matrices)


def flatten(value: object) -> list[float]:
    """Encode public results in ABI field order, including unused move slots."""
    if isinstance(value, complex):
        return [value.real, value.imag]
    if isinstance(value, (int, float)):
        return [float(value)]
    if isinstance(value, unitary.ChamberReduction):
        equal(len(value.moves), value.count)
        equal(0 <= value.count <= MOVE_COUNT, expected=True)
        return (
            flatten((value.theta, value.raw, value.c, value.moves))
            + [0.0] * (3 * (MOVE_COUNT - value.count))
            + [float(value.count)]
        )
    if is_dataclass(value):
        return [v for field in fields(value) for v in flatten(getattr(value, field.name))]
    if isinstance(value, (tuple, list)):
        return [v for item in value for v in flatten(item)]
    message = f"Unsupported replay result type: {type(value).__name__}"
    raise TypeError(message)


def replay_line(line: str) -> None:
    """Decode, call, and compare one R line; reusable by concurrent replay tests."""
    tag, precision, name, row, arguments, code, expected, field = line.split("\t")
    context = f"{precision} {name} {row}"
    equal(tag, "R")
    equal(precision in {"f64", "f32"}, expected=True)
    wide, narrow, layout = FUNCTIONS[name]
    function = narrow if precision == "f32" else wide
    values = (
        []
        if arguments == "-"
        else [struct.unpack("<d", bytes.fromhex(x)[::-1])[0] for x in arguments.split(",")]
    )
    args = arguments_for(layout, values)
    try:
        result = function(*args)
    except unitary.UnitaryError as error:
        equal(
            (context, error.code, error.name),
            (context, int(code), "" if field == "-" else field),
        )
    else:
        equal((context, 0), (context, int(code)))
        actual = ",".join(struct.pack("<d", v)[::-1].hex() for v in flatten(result))
        equal((context, actual), (context, expected))


def test_fixture_rows_replay() -> None:
    """Given all 738 R lines, when replayed, then codes, fields, and bits match."""
    differences = []
    for line in fixture_rows():
        try:
            replay_line(line)
        except (AssertionError, KeyError, TypeError, ValueError) as error:
            _, precision, name, row, *_ = line.split("\t")
            differences.append(f"{precision} {name} {row}: {error}")
    if differences:
        pytest.fail(f"{len(differences)} replay differences:\n" + "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given the stream, when counted, then all 26 public functions have both types."""
    rows = [line.split("\t") for line in fixture_rows()]
    exports: list[str] = vars(unitary)["__all__"]
    public = {name for name in exports if name.islower() and not name.endswith("_f32")}
    public.discard("__version__")
    names = {row[2] for row in rows}
    equal(len(public), FUNCTION_COUNT)
    equal(names, public)
    equal(names, set(FUNCTIONS))
    equal(Counter(row[1] for row in rows), {"f64": 369, "f32": 369})
    equal(
        {(row[1], row[2]) for row in rows},
        {(precision, name) for precision in ("f64", "f32") for name in public},
    )


def test_replay_runs_through_the_expected_layer() -> None:
    """Given the installed wheel, when replayed, then the pyo3 module is the layer in use."""
    expected = os.environ.get("RICEMATH_UNITARY_BACKEND", "ctypes")
    equal(vars(unitary)["BACKEND"], expected)
    if expected == "pyo3":
        module = __import__("sys").modules["pyrmathunitary._native_pyo3"]
        equal(Path(module.__file__).name.split(".")[0], "_native_pyo3")
        equal(
            unitary.rx.__module__ in {"pyrmathunitary", "pyrmathunitary._native_pyo3"},
            expected=True,
        )


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when reading rows, then fail with its name."""
    monkeypatch.delenv("RICEMATH_UNITARY_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_UNITARY_RESULTS"):
        fixture_rows()


def test_binding_fresh_points() -> None:
    """Given ten analytic points per function/type, then oracle bounds and Rust bits hold."""
    path = os.environ.get("RICEMATH_UNITARY_FRESH_RESULTS")
    if not path:
        pytest.fail("RICEMATH_UNITARY_FRESH_RESULTS must name the fresh replay stream")
    counts = Counter()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("F\t"):
            continue
        _, precision, name, dimension, arguments, oracle, bound, native = line.split("\t")
        counts[precision, name] += 1
        values = [float(x) for x in arguments.split(";")]
        wide, narrow, layout = FUNCTIONS[name]
        if layout in {"u", "uv"}:
            d = int(dimension)
            values = [float(d), float(d * d), *values]
        result = (narrow if precision == "f32" else wide)(*arguments_for(layout, values))
        raw = flatten(result)
        expected = [float(x) for x in native.split(";")]
        equal([struct.pack("<d", x) for x in raw], [struct.pack("<d", x) for x in expected])
        observed = raw
        if name == "symmetric_unitary_eigen":
            observed = raw[:4]
        elif name == "weyl_chamber":
            observed = raw[7:10]
        elif name == "kak_decompose":
            observed = raw[17:20]
        elif name == "kron_factor":
            observed = [abs(m[0][j]) for m in (result.a, result.b) for j in range(2)]
        reference = [float(x) for x in oracle.split(";")]
        equal(len(observed), len(reference))
        equal(
            all(abs(a - o) <= float(bound) for a, o in zip(observed, reference, strict=True)),
            expected=True,
        )
    equal(counts, {(p, n): 10 for p in ("f64", "f32") for n in FUNCTIONS})


def test_binding_error_mapping() -> None:
    """Given reachable failures and synthetic ABI kinds, then exception details survive."""
    for suffix in ("", "_f32"):
        with pytest.raises(unitary.InvalidInputError) as caught:
            getattr(unitary, "rx" + suffix)(float("nan"))
        error = caught.value
        equal(
            (error.code, error.position, error.name, error.reason),
            (257, 0, "theta", "must be finite"),
        )
        gate = getattr(unitary, "canonical_gate" + suffix)(0.5, 0.25, 0.125)
        with pytest.raises(unitary.NoValueError) as caught:
            getattr(unitary, "kron_factor" + suffix)(gate)
        equal(caught.value.status, 2)
        equal(bool(caught.value.reason), expected=True)
    for kind in range(1, 6):
        detail = native.Detail()
        detail.code, detail.field, detail.reason = kind + 512, b"phi", b"mapping probe"
        expected = {1: unitary.InvalidInputError, 2: unitary.NoValueError}.get(
            kind, unitary.UnitaryError
        )
        with pytest.raises(expected) as caught:
            native.check(detail.code, detail)
        error = caught.value
        equal(
            (error.code, error.status, error.position, error.name, error.reason),
            (kind + 512, kind, 1, "phi", "mapping probe"),
        )
        equal(type(error), expected)
