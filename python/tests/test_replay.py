# Copyright 2026 Kevin J. Rice
"""Replay the complete native fixture stream through the public Python API."""

import os
import struct
from collections import Counter
from dataclasses import fields, is_dataclass
from pathlib import Path

import pytest
import ricemath_unitary as unitary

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


def fixture_rows() -> list[str]:
    """Read the required native stream and validate its framing and row count."""
    path = os.environ.get("RICEMATH_UNITARY_RESULTS")
    if not path:
        pytest.fail("RICEMATH_UNITARY_RESULTS must name the native replay file")
    lines = Path(path).read_text().splitlines()
    assert lines and lines[-1].startswith("END "), "missing final END count"
    rows = lines[:-1]
    assert len(rows) == int(lines[-1][4:]) == 738, "fixture/END count must equal 738"
    for line in rows:
        parts = line.split("\t")
        assert len(parts) == 8 and parts[0] == "R", f"bad replay row: {line}"
        assert parts[1] in {"f64", "f32"}, f"bad precision: {line}"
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
        assert len(value.moves) == value.count <= 10, "chamber move count"
        return (
            flatten((value.theta, value.raw, value.c, value.moves))
            + [0.0] * (3 * (10 - value.count))
            + [float(value.count)]
        )
    if is_dataclass(value):
        return [v for field in fields(value) for v in flatten(getattr(value, field.name))]
    return [v for item in value for v in flatten(item)]


def replay_line(line: str) -> None:
    """Decode, call, and compare one R line; reusable by concurrent replay tests."""
    tag, precision, name, row, arguments, code, expected, field = line.split("\t")
    context = f"{precision} {name} {row}"
    assert tag == "R" and precision in {"f64", "f32"}, context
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
        assert (error.code, error.name) == (int(code), "" if field == "-" else field), (
            f"{context}: error code/name {(error.code, error.name)!r} != {(code, field)!r}"
        )
    else:
        assert int(code) == 0, f"{context}: expected error {code}, call succeeded"
        actual = ",".join(struct.pack("<d", v)[::-1].hex() for v in flatten(result))
        assert actual == expected, f"{context}: result bits {actual} != {expected}"


def test_fixture_rows_replay() -> None:
    """Given all 738 R lines, when replayed, then codes, fields, and bits match."""
    differences = []
    for line in fixture_rows():
        try:
            replay_line(line)
        except (AssertionError, KeyError, TypeError, ValueError) as error:
            _, precision, name, row, *_ = line.split("\t")
            differences.append(f"{precision} {name} {row}: {error}")
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then all 26 public functions have both types."""
    rows = [line.split("\t") for line in fixture_rows()]
    public = {name for name in unitary.__all__ if name.islower() and not name.endswith("_f32")}
    public.discard("__version__")
    names = {row[2] for row in rows}
    assert len(public) == 26
    assert names == public == set(FUNCTIONS)
    assert Counter(row[1] for row in rows) == {"f64": 369, "f32": 369}
    assert {(row[1], row[2]) for row in rows} == {
        (precision, name) for precision in ("f64", "f32") for name in public
    }


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when reading rows, then fail with its name."""
    monkeypatch.delenv("RICEMATH_UNITARY_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_UNITARY_RESULTS"):
        fixture_rows()
