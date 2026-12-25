# Copyright 2026 Kevin J. Rice
"""Compare the C-library functions added to Python with the reference files of tests/data/."""

from pathlib import Path

import pyrmathunitary as unitary
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
FILES = [
    "canonical_fidelity",
    "weyl_class",
    "ent_power",
    "diamond",
    "operator_schmidt",
    "synthesis",
    "weyl_mirror",
    "euler_sx",
    "euler_other",
    "gates2",
]
EPS = {"": 2.0**-52, "_f32": 2.0**-23}
MATRIX = {
    "entangling_power",
    "operator_entanglement",
    "mirror_weyl_coordinates",
    "cnot_count",
}
MATRIX |= {
    "synthesize",
    "zsx_angles",
    "psx_angles",
    "xyx_angles",
    "xzx_angles",
    "yzy_angles",
}
FIDELITY = {
    "canonical_overlap": (0, 1),
    "canonical_process_fidelity": (2,),
    "canonical_average_gate_infidelity": (3,),
}
NEW = [
    "canonical_average_gate_infidelity",
    "canonical_overlap",
    "canonical_process_fidelity",
    "cnot_count",
    "cnot_count_from_weyl",
    "cphase",
    "diamond_distance_from_phases",
    "diamond_distance_one_qubit",
    "entangling_power",
    "entangling_power_from_weyl",
    "fsim",
    "is_perfect_entangler",
    "locally_equivalent",
    "mirror_from_weyl",
    "mirror_weyl_coordinates",
    "operator_entanglement",
    "operator_entanglement_from_weyl",
    "operator_schmidt_from_weyl",
    "psx_angles",
    "rxx",
    "ryy",
    "rzz",
    "synthesize",
    "three_cnot_angles",
    "three_cnot_circuit",
    "xyx_angles",
    "xzx_angles",
    "yzy_angles",
    "zsx_angles",
]
GATES = {"rxx", "ryy", "rzz", "cphase", "fsim"}


def numbers(text: str) -> list[float]:
    """Split a semicolon list; a lone dash is an empty list."""
    return [] if text in {"", "-"} else [float(x) for x in text.split(";")]


def mat(values: list[float], size: int) -> list[list[complex]]:
    """Build a row-major complex matrix from re;im pairs."""
    z = [complex(values[i], values[i + 1]) for i in range(0, len(values), 2)]
    return [z[i * size : (i + 1) * size] for i in range(size)]


def flat(value: object) -> list[float]:
    """Flatten a public result into real numbers (complex entries give re and im)."""
    if isinstance(value, complex):
        return [value.real, value.imag]
    if isinstance(value, (int, float)):
        return [float(value)]
    if hasattr(value, "__dataclass_fields__"):
        return [float(getattr(value, n)) for n in value.__dataclass_fields__]
    return [x for item in value for x in flat(item)]


def rows(suffix: str) -> list[dict[str, str]]:
    """Read every row of the new functions from the reference files of one precision."""
    names = {n for n in dir(unitary) if not n.startswith("_")}
    out = []
    for stem in FILES:
        lines = [
            x
            for x in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines()
            if x[:1] != "#"
        ]
        head = lines[0].split("\t")
        for line in lines[1:]:
            row = dict(zip(head, line.split("\t"), strict=True))
            row["file"] = stem
            if row["function"] + suffix in names and row["function"] != "controlled":
                out.append(row)
    return out


def call(row: dict[str, str], suffix: str) -> tuple[object, list[float]]:
    """Call the function of a row with its arguments, returning the result and its checked slots."""
    name = row["function"]
    values = numbers(row["args"])
    function = getattr(unitary, name + suffix)
    if name in MATRIX:
        args: list = [mat(values[:32] if name != "cnot_count" else values, 4)]
        if name in {
            "zsx_angles",
            "psx_angles",
            "xyx_angles",
            "xzx_angles",
            "yzy_angles",
        }:
            args = [mat(values, 2)]
        if name == "cnot_count":
            args.append(float(row["tol"]))
    elif name == "locally_equivalent":
        args = [mat(values[:32], 4), mat(values[32:64], 4), values[64]]
    elif name == "diamond_distance_one_qubit":
        args = [mat(values[:8], 2), mat(values[8:], 2)]
    elif name == "diamond_distance_from_phases":
        args = [values]
    elif name in FIDELITY:
        args = [values[:3], values[3:]]
    elif name == "cnot_count_from_weyl":
        args = [values, float(row["tol"])]
    elif name in GATES:
        args = values
    else:
        args = [values]
    return function(*args), args


def check_row(row: dict, suffix: str) -> None:
    """Compare one reference row with the result of the new function."""
    name = row["function"]
    result, _ = call(row, suffix)
    want = numbers(row["o"])
    scale = numbers(row["scale"])
    k = numbers(row["k"])
    got = flat(result)
    if name in FIDELITY:
        want = [want[i] for i in FIDELITY[name]]
        scale = [scale[i] for i in FIDELITY[name]]
        k = [k[i] for i in FIDELITY[name]]
    if name in {"is_perfect_entangler", "locally_equivalent"}:
        if bool(result) != bool(want[0]):
            pytest.fail(f"{name} {row['case']}: {result} != {want}")
        return
    if name in {"cnot_count", "cnot_count_from_weyl"}:
        if result != int(want[0]):
            pytest.fail(f"{name} {row['case']}: {result} != {want}")
        return
    bound = k[0] * EPS[suffix] * scale[0]
    if len(got) != len(want):
        pytest.fail(f"{name} {row['case']}: length {len(got)} != {len(want)}")
    for g, w, kk, s in zip(got, want, k * len(got), scale * len(got), strict=False):
        limit = kk * EPS[suffix] * s if len(k) == len(got) else bound
        if abs(g - w) > limit:
            pytest.fail(f"{name} {row['case']}: |{g} - {w}| > {limit}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reference_rows(suffix: str) -> None:
    """Given each reference row of a new function, when called, then it is within k*eps*scale."""
    checked = set()
    for row in rows(suffix):
        if row["error"] != "-":
            continue
        check_row(row, suffix)
        checked.add(row["function"])
    functions = set(NEW)
    if not functions <= checked:
        pytest.fail(f"missing reference rows: {functions - checked}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_inputs(suffix: str) -> None:
    """Given an invalid input, when a new function is called, then InvalidInputError is raised."""
    nan = float("nan")
    for name, args in (
        ("rxx", (nan,)),
        ("cphase", (nan,)),
        ("fsim", (0.1, nan)),
        ("cnot_count_from_weyl", ([nan, 0.0, 0.0], 1e-9)),
        ("is_perfect_entangler", ([nan, 0.0, 0.0],)),
        ("entangling_power_from_weyl", ([nan, 0.0, 0.0],)),
        ("canonical_overlap", ([nan, 0.0, 0.0], [0.0, 0.0, 0.0])),
        ("diamond_distance_from_phases", ([],)),
        ("synthesize", ([[2.0, 0, 0, 0]] * 4,)),
        ("xyx_angles", ([[2.0, 0], [0, 2.0]],)),
    ):
        with pytest.raises(unitary.InvalidInputError):
            getattr(unitary, name + suffix)(*args)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_vector_and_matrix_shape(suffix: str) -> None:
    """Given a wrong vector length or matrix shape, when called, then ValueError is raised."""
    with pytest.raises(ValueError, match="vector length"):
        getattr(unitary, "mirror_from_weyl" + suffix)([0.0, 0.0])
    with pytest.raises(ValueError, match="matrix shape"):
        getattr(unitary, "entangling_power" + suffix)([[1.0]])
