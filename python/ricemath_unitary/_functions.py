# Copyright 2026 Kevin J. Rice
"""Python values and table-driven gate calls; row-major basis index is 2 q0 + q1."""

import ctypes as ct
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import TypeAlias

from . import _native as native

Mat2: TypeAlias = tuple[tuple[complex, complex], tuple[complex, complex]]
Mat4: TypeAlias = tuple[tuple[complex, ...], ...]


class MoveKind(IntEnum):
    """Native Weyl chamber reduction operations."""

    NONE = 0
    SHIFT = 1
    SWAP = 2
    FLIP = 3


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
    size = len(kind().m)
    try:
        valid = len(value) == size and all(len(row) == size for row in value)
    except TypeError:
        valid = False
    if not valid:
        message = f"matrix shape must be {size} x {size}"
        raise ValueError(message)
    out = kind()
    for i, row in enumerate(value):
        for j, number in enumerate(row):
            z = complex(number)
            out.m[i][j].re, out.m[i][j].im = z.real, z.imag
    return out


def bind(entry: tuple, suffix: str) -> object:
    """Bind one public signature and precision to a stateless native call."""
    name, parameters, kinds, output, c_name = entry
    kinds = kinds.split()
    types = native.TYPES[suffix]
    returns = globals()["EulerAngles"] if output == "euler_angles" else globals()[output.title()]
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float if k == "r" else Mat2)
            for p, k in zip(parameters.split(), kinds, strict=True)
        ],
        return_annotation=returns,
    )
    function = getattr(native.LIB, "rm_unitary_" + c_name + suffix)

    def call(*args: object, **kwargs: object) -> object:
        """Return the native result or raise its per-call error."""
        bound = signature.bind(*args, **kwargs)
        inputs = [
            v if k == "r" else ct.byref(matrix(v, types[k]))
            for k, v in zip(kinds, bound.arguments.values(), strict=True)
        ]
        result, detail = types[output](), native.Detail()
        code = function(*inputs, ct.byref(result), ct.byref(detail))
        native.check(code, detail)
        if output == "euler_angles":
            return returns(result.theta, result.phi, getattr(result, "lambda"), result.phase)
        return tuple(tuple(complex(z.re, z.im) for z in row) for row in result.m)

    call.__name__ = call.__qualname__ = name + suffix
    precision = "f32" if suffix else "f64"
    call.__doc__ = f"Compute {name} in {precision} precision; angles are radians."
    call.__signature__ = signature
    call.__annotations__ = {p: v.annotation for p, v in signature.parameters.items()}
    call.__annotations__["return"] = returns
    return call


for _entry in native.GATES:
    for _suffix in native.TYPES:
        globals()[_entry[0] + _suffix] = bind(_entry, _suffix)
