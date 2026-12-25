# Copyright 2026 Kevin J. Rice
"""Python values and table-driven gate calls; row-major basis index is 2 q0 + q1."""

import ctypes as ct
from collections.abc import Sequence
from inspect import Parameter, Signature
from typing import Any

from . import _native as native
from ._records import RECORDS, Mat2, Mat4, MoveKind

# The record types live in _records, so that the pyo3 path needs no C library.
globals().update(RECORDS)


def matrix(value: object, kind: type[ct.Structure]) -> ct.Structure:
    """Validate row count and column count before converting numeric entries."""
    rows: Any = value  # any caller value; the shape check below rejects non-matrices
    size = len(kind().m)
    try:
        valid = len(rows) == size and all(len(row) == size for row in rows)
    except TypeError:
        valid = False
    if not valid:
        message = f"matrix shape must be {size} x {size}"
        raise ValueError(message)
    out = kind()
    for i, row in enumerate(rows):
        for j, number in enumerate(row):
            z = complex(number)
            out.m[i][j].re, out.m[i][j].im = z.real, z.imag
    return out


# Additional rows use the prototypes and layouts already supplied by the native layer.
FUNCTIONS = list(native.GATES)
for _names, _parameters, _kinds, _output in [
    ("special_unitary", "u", "mat4", "special"),
    ("magic_basis", "u", "mat4", "mat4"),
    ("from_magic_basis", "y", "mat4", "mat4"),
    ("symmetric_unitary_eigen", "m", "mat4", "symmetric_eigen"),
    ("weyl_chamber", "phases", "v4", "chamber_reduction"),
    ("weyl_coordinates makhlin_invariants", "u", "mat4", "v3"),
    ("makhlin_from_weyl", "c", "v3", "v3"),
    ("kak_decompose", "u", "mat4", "kak_decomposition"),
    ("kron_factor", "u", "mat4", "local_factors"),
    ("unitarity_defect", "d u", "n slice", "r"),
    ("trace_overlap", "d u v", "n slice slice", "complex"),
    ("zsx_angles psx_angles", "u", "mat2", "v4"),
    ("entangling_power_from_weyl operator_entanglement_from_weyl", "c", "v3", "r"),
    ("operator_schmidt_from_weyl", "c", "v3", "v4"),
    ("mirror_from_weyl three_cnot_angles", "c", "v3", "v3"),
    ("three_cnot_circuit", "angles", "v3", "mat4"),
    ("entangling_power operator_entanglement", "u", "mat4", "r"),
    ("mirror_weyl_coordinates", "u", "mat4", "v3"),
    ("synthesize", "u", "mat4", "mat4"),
    ("locally_equivalent", "u v tol", "mat4 mat4 r", "flag"),
    ("cnot_count_from_weyl", "c tol", "v3 r", "uint32"),
    ("cnot_count", "u tol", "mat4 r", "uint32"),
    ("is_perfect_entangler", "c", "v3", "flag"),
    ("diamond_distance_one_qubit", "u v", "mat2 mat2", "r"),
    ("diamond_distance_from_phases", "phases", "rslice", "r"),
    ("canonical_overlap", "c e", "v3 v3", "complex"),
    (
        "canonical_process_fidelity canonical_average_gate_infidelity",
        "c e",
        "v3 v3",
        "r",
    ),
    (
        (
            "process_fidelity average_gate_fidelity average_gate_infidelity "
            "frobenius_distance phase_invariant_distance"
        ),
        "d u v",
        "n slice slice",
        "r",
    ),
]:
    FUNCTIONS.extend((n, _parameters, _kinds, _output, n) for n in _names.split())


def argument(argument_value: object, kind: str, types: dict) -> list:
    """Copy one argument into live C storage, including slice lengths."""
    value: Any = argument_value  # a scalar or a sequence, selected by kind
    if kind in {"r", "n"}:
        return [value]
    if kind == "slice":
        array = (types["complex"] * max(1, len(value)))()
        for entry, number in zip(array, value, strict=False):
            z = complex(number)
            entry.re, entry.im = z.real, z.imag
        return [array, len(value)]
    if kind == "rslice":
        return [(types["r"] * max(1, len(value)))(*value), len(value)]
    if kind in {"v3", "v4"}:
        size = int(kind[1])
        if len(value) != size:
            message = f"vector length must be {size}"
            raise ValueError(message)
        return [(types["r"] * size)(*value)]
    return [ct.byref(matrix(value, types[kind]))]


def decode(native_value: object) -> object:
    """Copy native scalars, arrays, matrices, and records into public values."""
    value: Any = native_value  # a ctypes scalar, array or structure
    if hasattr(value, "m"):
        return tuple(tuple(decode(z) for z in row) for row in value.m)
    if hasattr(value, "re"):
        return complex(value.re, value.im)
    if isinstance(value, ct.Array):
        return tuple(decode(v) for v in value)
    if isinstance(value, ct.Structure):
        names = [field[0] for field in value._fields_]
        members: list[Any] = [decode(getattr(value, name)) for name in names]
        if "moves" in names:
            members[names.index("moves")] = members[names.index("moves")][: value.count]
        if "kind" in names:
            members[0] = MoveKind(members[0])
        record = "".join(part.title() for part in type(value).__name__.split("_"))
        return globals()[record](*members)
    return value.value if hasattr(value, "value") else value


def bind(entry: tuple, suffix: str) -> object:
    """Bind one public signature and precision to a stateless native call."""
    name, parameters, kinds, output, c_name = entry
    kinds = kinds.split()
    types = native.TYPES[suffix]
    annotations = {
        "r": float,
        "n": int,
        "slice": Sequence[complex],
        "rslice": Sequence[float],
        "mat2": Mat2,
        "mat4": Sequence[Sequence[complex]],
        "v3": Sequence[float],
        "v4": Sequence[float],
    }
    returns = {
        "r": float,
        "complex": complex,
        "v3": tuple[float, float, float],
        "v4": tuple[float, float, float, float],
        "flag": bool,
        "uint32": int,
        "special": tuple[Mat4, float],
    }.get(output)
    if returns is None:
        returns = globals()["".join(part.title() for part in output.split("_"))]
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[k])
            for p, k in zip(parameters.split(), kinds, strict=True)
        ],
        return_annotation=returns,
    )
    function = getattr(native.LIB, "rm_unitary_" + c_name + suffix)

    def call(*args: object, **kwargs: object) -> object:
        """Return the native result or raise its per-call error."""
        bound = signature.bind(*args, **kwargs)
        inputs = [
            item
            for k, v in zip(kinds, bound.arguments.values(), strict=True)
            for item in argument(v, k, types)
        ]
        if output == "special":
            results = [types["mat4"](), types["r"]()]
        else:
            sizes = {"v3": 3, "v4": 4}
            kind = "int32" if output == "flag" else output
            result_type = types["r"] * sizes[output] if output in sizes else types[kind]
            results = [result_type()]
        detail = native.Detail()
        code = function(
            *inputs,
            *(r if isinstance(r, ct.Array) else ct.byref(r) for r in results),
            ct.byref(detail),
        )
        native.check(code, detail)
        if output == "special":
            return tuple(decode(r) for r in results)
        return bool(results[0].value) if output == "flag" else decode(results[0])

    call.__name__ = call.__qualname__ = name + suffix
    precision = "f32" if suffix else "f64"
    call.__doc__ = f"Compute {name} in {precision} precision; angles are radians."
    call.__signature__ = signature
    call.__annotations__ = {p: v.annotation for p, v in signature.parameters.items()}
    call.__annotations__["return"] = returns
    return call


for _entry in FUNCTIONS:
    for _suffix in native.TYPES:
        globals()[_entry[0] + _suffix] = bind(_entry, _suffix)
