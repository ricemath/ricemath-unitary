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
    filename = {
        "darwin": "libricemath_unitary_capi.dylib",
        "win32": "ricemath_unitary_capi.dll",
    }.get(
        sys.platform,
        "libricemath_unitary_capi.so",
    )
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_UNITARY_LIB")
    try:
        return ct.CDLL(configured if configured is not None else str(default))
    except OSError as error:
        message = f"RICEMATH_UNITARY_LIB={configured!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error


def structure(name: str, fields: list) -> type[ct.Structure]:
    """Define a C record without duplicating layouts across precisions."""
    return type(name, (ct.Structure,), {"_fields_": fields})


Detail = structure(
    "rm_unitary_error_detail",
    [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ],
)
Move = structure("rm_unitary_chamber_move", [(n, ct.c_int32) for n in ("kind", "a", "b")])


def layouts(real: type) -> dict:
    """Construct every precision-dependent C record from one definition."""
    types = {"r": real, "n": ct.c_size_t, "chamber_move": Move}
    definitions = {
        "complex": [("re", real), ("im", real)],
        "mat2": lambda: [("m", types["complex"] * 2 * 2)],
        "mat4": lambda: [("m", types["complex"] * 4 * 4)],
        "euler_angles": [(n, real) for n in ("theta", "phi", "lambda", "phase")],
        "symmetric_eigen": [("phases", real * 4), ("o", real * 4 * 4)],
        "chamber_reduction": [
            ("theta", real * 4),
            ("raw", real * 3),
            ("c", real * 3),
            ("moves", Move * 10),
            ("count", ct.c_uint32),
        ],
        "local_factors": lambda: [("phase", real), ("a", types["mat2"]), ("b", types["mat2"])],
        "kak_decomposition": lambda: [
            ("phase", real),
            ("a0", types["mat2"]),
            ("a1", types["mat2"]),
            ("c", real * 3),
            ("b0", types["mat2"]),
            ("b1", types["mat2"]),
        ],
    }
    for name, fields in definitions.items():
        types[name] = structure(name, fields() if callable(fields) else fields)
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
PROTOTYPES = (
    [(c, kinds, out) for _, _, kinds, out, c in GATES]
    + [
        ("magic_basis", "mat4", "mat4"),
        ("from_magic_basis", "mat4", "mat4"),
        ("symmetric_unitary_eigen", "mat4", "symmetric_eigen"),
        ("weyl_chamber", "*r", "chamber_reduction"),
        ("weyl_coordinates", "mat4", "r"),
        ("makhlin_invariants", "mat4", "r"),
        ("makhlin_from_weyl", "*r", "r"),
        ("kak_decompose", "mat4", "kak_decomposition"),
        ("kron_factor", "mat4", "local_factors"),
        ("special_unitary", "mat4 *mat4", "r"),
        ("unitarity_defect", "n *complex n", "r"),
        ("trace_overlap", "n *complex n *complex n", "complex"),
    ]
    + [
        (n, "n *complex n *complex n", "r")
        for n in (
            "process_fidelity",
            "average_gate_fidelity",
            "average_gate_infidelity",
            "frobenius_distance",
            "phase_invariant_distance",
        )
    ]
)
LIB = load()
TYPES = {"": layouts(ct.c_double), "_f32": layouts(ct.c_float)}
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
        self.code = code
        self.status = LIB.rm_unitary_error_kind(code)
        self.status_name = LIB.rm_unitary_error_kind_name(code).decode()
        self.position = (code >> 8) - 1 if code >> 8 else None
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(UnitaryError, ValueError):
    """An input fails the native validation rules."""


class NoValueError(UnitaryError, ArithmeticError):
    """The requested decomposition has no value."""


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception associated with a nonzero native status."""
    if code:
        raise {1: InvalidInputError, 2: NoValueError}.get(
            LIB.rm_unitary_error_kind(code), UnitaryError
        )(
            code,
            detail,
        )
