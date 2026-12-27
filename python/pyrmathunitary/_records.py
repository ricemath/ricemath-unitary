# Copyright 2026 Kevin J. Rice
"""Public value types shared by the ctypes layer and the pyo3 module; no C library is loaded."""

from dataclasses import make_dataclass
from enum import IntEnum
from typing import TypeAlias

Mat2: TypeAlias = tuple[tuple[complex, complex], tuple[complex, complex]]
Mat4: TypeAlias = tuple[tuple[complex, ...], ...]


class LibraryNotFoundError(OSError):
    """The configured library or repository build cannot be loaded."""


# Native Weyl chamber reduction operations, numbered as in the C header.
class MoveKind(IntEnum):
    """Native Weyl chamber reduction operations, numbered as in the C header."""

    NONE = 0  # noqa
    SHIFT = 1
    SWAP = 2  # noqa
    FLIP = 3  # noqa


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
RECORDS: dict[str, type] = {}
for _schema in _RECORDS.splitlines():
    _name, *_members = _schema.split()
    _items = [(n, _fields[t]) for n, t in (m.split(":") for m in _members)]
    _record = make_dataclass(_name, _items, frozen=True)
    _record.__module__ = __name__
    RECORDS[_name] = _record
    globals()[_name] = _record
    if _name == "ChamberMove":
        _fields["moves"] = tuple[_record, ...]
