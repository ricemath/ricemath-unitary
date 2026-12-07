# Copyright 2026 Kevin J. Rice
"""Python values and table-driven gate calls; row-major basis index is 2 q0 + q1."""

import ctypes as ct
from collections.abc import Sequence
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import Any, TypeAlias

from . import _native as native

Mat2: TypeAlias = tuple[tuple[complex, complex], tuple[complex, complex]]
Mat4: TypeAlias = tuple[tuple[complex, ...], ...]


# Native Weyl chamber reduction operations, numbered as in the C header.
MoveKind = IntEnum("MoveKind", "NONE SHIFT SWAP FLIP", start=0, module=__name__)


# Record schemas share the same field order as the public stubs.
_RECORDS = """EulerAngles theta:real phi:real lambda_:real phase:real
SymmetricEigen phases:vector o:rows
ChamberMove kind:move a:integer b:integer
ChamberReduction theta:vector raw:vector c:vector moves:moves count:integer
LocalFactors phase:real a:matrix b:matrix
KakDecomposition phase:real a0:matrix a1:matrix c:vector b0:matrix b1:matrix"""
_fields = {
    "real": float,
    "integer": int,
    "move": MoveKind,
    "vector": tuple[float, ...],
    "rows": tuple[tuple[float, ...], ...],
    "matrix": Mat2,
}
for _schema in _RECORDS.splitlines():
    _name, *_members = _schema.split()
    _items = [(n, _fields[t]) for n, t in (m.split(":") for m in _members)]
    _record = make_dataclass(_name, _items, frozen=True)
    _record.__module__ = __name__
    globals()[_name] = _record
    if _name == "ChamberMove":
        _fields["moves"] = tuple[_record, ...]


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
        "mat2": Mat2,
        "mat4": Sequence[Sequence[complex]],
        "v3": Sequence[float],
        "v4": Sequence[float],
    }
    returns = {
        "r": float,
        "complex": complex,
        "v3": tuple[float, float, float],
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
            result_type = types["r"] * 3 if output == "v3" else types[output]
            results = [result_type()]
        detail = native.Detail()
        code = function(
            *inputs,
            *(r if isinstance(r, ct.Array) else ct.byref(r) for r in results),
            ct.byref(detail),
        )
        native.check(code, detail)
        return tuple(decode(r) for r in results) if output == "special" else decode(results[0])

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
