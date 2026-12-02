# Copyright 2026 Kevin J. Rice
"""Stateless ctypes ABI, shared layouts, prototypes, and error conversion."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository build cannot be loaded."""


def load() -> ct.CDLL:
    """Load an explicit library path, otherwise the repository release build."""
    libraries = {"darwin": "libricemath_unitary_capi.dylib", "win32": "ricemath_unitary_capi.dll"}
    filename = libraries.get(sys.platform, "libricemath_unitary_capi.so")
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_UNITARY_LIB")
    try:
        return ct.CDLL(configured if configured is not None else str(default))
    except OSError as error:
        message = f"RICEMATH_UNITARY_LIB={configured!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error


def layouts(real: type) -> dict:
    """Build every C layout; fields use name:type followed by array dimensions."""
    types = {
        "r": real,
        "n": ct.c_size_t,
        "i32": ct.c_int32,
        "u32": ct.c_uint32,
        "u64": ct.c_uint64,
        "double": ct.c_double,
        "char": ct.c_char,
    }
    detail = "error_detail code:i32 set:u32 expected:u64 found:u64 index:u64 "
    detail += "expected_value:double found_value:double field:char,32 reason:char,128"
    definitions = (
        detail
        + """
chamber_move kind:i32 a:i32 b:i32
complex re:r im:r
mat2 m:complex,2,2
mat4 m:complex,4,4
euler_angles theta:r phi:r lambda:r phase:r
symmetric_eigen phases:r,4 o:r,4,4
chamber_reduction theta:r,4 raw:r,3 c:r,3 moves:chamber_move,10 count:u32
local_factors phase:r a:mat2 b:mat2
kak_decomposition phase:r a0:mat2 a1:mat2 c:r,3 b0:mat2 b1:mat2"""
    )
    for definition in definitions.splitlines():
        name, *fields = definition.split()
        members = []
        for field in fields:
            member, kind = field.split(":")
            base, *dimensions = kind.split(",")
            ctype = types[base]
            for dimension in reversed(dimensions):
                ctype *= int(dimension)
            members.append((member, ctype))
        types[name] = type(name, (ct.Structure,), {"_fields_": members})
    return types


# Entries are (public name, parameter names, input kinds, output kind, C suffix).
GATES = (
    [(n, "theta", "r", "mat2", n) for n in ("rx", "ry", "rz")]
    + [
        ("u3", "theta phi lambda_", "r r r", "mat2", "u3"),
        ("canonical_gate", "a b c", "r r r", "mat4", "canonical_gate"),
        ("kron", "a b", "mat2 mat2", "mat4", "kron"),
    ]
    + [(n, "u", "mat2", "euler_angles", n) for n in ("zyz_angles", "u3_angles", "zxz_angles")]
)
PROTOTYPES = [(c, kinds, out) for _, _, kinds, out, c in GATES]
for names, kinds, out in [
    ("magic_basis from_magic_basis", "mat4", "mat4"),
    ("symmetric_unitary_eigen", "mat4", "symmetric_eigen"),
    ("weyl_chamber", "*r", "chamber_reduction"),
    ("weyl_coordinates makhlin_invariants", "mat4", "r"),
    ("makhlin_from_weyl", "*r", "r"),
    ("kak_decompose", "mat4", "kak_decomposition"),
    ("kron_factor", "mat4", "local_factors"),
    ("special_unitary", "mat4 *mat4", "r"),
    ("unitarity_defect", "n *complex n", "r"),
    ("trace_overlap", "n *complex n *complex n", "complex"),
    (
        (
            "process_fidelity average_gate_fidelity average_gate_infidelity "
            "frobenius_distance phase_invariant_distance"
        ),
        "n *complex n *complex n",
        "r",
    ),
]:
    PROTOTYPES.extend((n, kinds, out) for n in names.split())
LIB = load()
TYPES = {"": layouts(ct.c_double), "_f32": layouts(ct.c_float)}
Detail = TYPES[""]["error_detail"]
for suffix, types in TYPES.items():
    for name, kinds, output in PROTOTYPES:
        function = getattr(LIB, "rm_unitary_" + name + suffix)
        function.argtypes = [
            types[k] if k in {"r", "n"} else ct.POINTER(types[k.lstrip("*")]) for k in kinds.split()
        ] + [ct.POINTER(types[output]), ct.POINTER(Detail)]
        function.restype = ct.c_int32
for name, arguments, result in (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
    function = getattr(LIB, "rm_unitary_" + name)
    function.argtypes, function.restype = arguments, result


class UnitaryError(Exception):
    """A C status with the error details owned by this call."""

    def __init__(self, code: int, detail: ct.Structure) -> None:
        """Copy details before the caller releases its C record."""
        self.code: int = code
        self.status: int = LIB.rm_unitary_error_kind(code)
        self.status_name: str = LIB.rm_unitary_error_kind_name(code).decode()
        self.position: int | None = (code >> 8) - 1 if code >> 8 else None
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(UnitaryError, ValueError):
    """An input fails the native validation rules."""


class NoValueError(UnitaryError, ArithmeticError):
    """The requested decomposition has no value."""


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception associated with a nonzero native status."""
    if code:
        error = {1: InvalidInputError, 2: NoValueError}.get(
            LIB.rm_unitary_error_kind(code),
            UnitaryError,
        )
        raise error(code, detail)
