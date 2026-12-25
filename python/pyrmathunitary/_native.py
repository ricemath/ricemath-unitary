# Copyright 2026 Kevin J. Rice
"""Stateless ctypes ABI, shared layouts, prototypes, and error conversion."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._records import LibraryNotFoundError


def module_file() -> str | None:
    """Return the file of the compiled pyo3 module without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return None if spec is None else spec.origin


def load() -> ct.CDLL:
    """Load the explicit path, the wheel _lib/ copy, the repository build, or the module file."""
    libraries = {
        "darwin": "libricemath_unitary_capi.dylib",
        "win32": "ricemath_unitary_capi.dll",
    }
    filename = libraries.get(sys.platform, "libricemath_unitary_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    module = module_file()
    configured = os.environ.get("RICEMATH_UNITARY_LIB")
    if configured is not None:
        candidate = configured
    elif bundled.is_file():
        candidate = str(bundled)
    elif default.is_file() or module is None:
        candidate = str(default)
    else:
        candidate = module
    try:
        return ct.CDLL(candidate)
    except OSError as error:
        message = (
            f"RICEMATH_UNITARY_LIB={configured!r}; wheel library: {bundled}; "
            f"repository library: {default}; pyo3 module file: {module}: {error}"
        )
        raise LibraryNotFoundError(message) from error


def layouts(real: type) -> dict:
    """Build every C layout; fields use name:type followed by array dimensions."""
    scalars = "size_t int32 uint32 uint64 double char"
    types = {n: getattr(ct, "c_" + n) for n in scalars.split()}
    types["r"] = real
    types["n"] = ct.c_size_t
    detail = (
        "error_detail code:int32 set:uint32 expected:uint64 found:uint64 index:uint64 "
    )
    detail += "expected_value:double found_value:double field:char,32 reason:char,128"
    definitions = f"""{detail}
chamber_move kind:int32 a:int32 b:int32
complex re:r im:r
mat2 m:complex,2,2
mat4 m:complex,4,4
euler_angles theta:r phi:r lambda:r phase:r
symmetric_eigen phases:r,4 o:r,4,4
chamber_reduction theta:r,4 raw:r,3 c:r,3 moves:chamber_move,10 count:uint32
local_factors phase:r a:mat2 b:mat2
kak_decomposition phase:r a0:mat2 a1:mat2 c:r,3 b0:mat2 b1:mat2"""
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


# Shared schemas: Python name/parameters/input kinds/output kind/C suffix.
GATES = []
for names, parameters, kinds, out in [
    ("rx ry rz", "theta", "r", "mat2"),
    ("u3", "theta phi lambda_", "r r r", "mat2"),
    ("canonical_gate", "a b c", "r r r", "mat4"),
    ("kron", "a b", "mat2 mat2", "mat4"),
    (
        "zyz_angles u3_angles zxz_angles xyx_angles xzx_angles yzy_angles",
        "u",
        "mat2",
        "euler_angles",
    ),
    ("rxx ryy rzz", "theta", "r", "mat4"),
    ("cphase", "phi", "r", "mat4"),
    ("fsim", "theta phi", "r r", "mat4"),
]:
    GATES.extend((n, parameters, kinds, out, n) for n in names.split())
PROTOTYPES = [(c, kinds, out) for _, _, kinds, out, c in GATES]
_SCHEMAS = """magic_basis,from_magic_basis mat4 mat4
symmetric_unitary_eigen mat4 symmetric_eigen
weyl_chamber *r chamber_reduction
weyl_coordinates,makhlin_invariants mat4 r
makhlin_from_weyl *r r
kak_decompose mat4 kak_decomposition
kron_factor mat4 local_factors
special_unitary mat4,*mat4 r
unitarity_defect n,*complex,n r
trace_overlap n,*complex,n,*complex,n complex
"""
_SCHEMAS += "process_fidelity,average_gate_fidelity,average_gate_infidelity,"
_SCHEMAS += "frobenius_distance,phase_invariant_distance n,*complex,n,*complex,n r"
_SCHEMAS += """\nzsx_angles,psx_angles mat2 r
entangling_power_from_weyl,operator_entanglement_from_weyl *r r
operator_schmidt_from_weyl,mirror_from_weyl,three_cnot_angles *r r
entangling_power,operator_entanglement mat4 r
mirror_weyl_coordinates mat4 r
locally_equivalent mat4,mat4,r int32
cnot_count_from_weyl *r,r uint32
cnot_count mat4,r uint32
is_perfect_entangler *r int32
diamond_distance_one_qubit mat2,mat2 r
diamond_distance_from_phases *r,n r
canonical_overlap *r,*r complex
canonical_process_fidelity,canonical_average_gate_infidelity *r,*r r
three_cnot_circuit *r mat4
synthesize mat4 mat4
"""
for schema in _SCHEMAS.splitlines():
    names, kinds, out = schema.split()
    PROTOTYPES.extend((n, kinds.replace(",", " "), out) for n in names.split(","))
LIB = load()
TYPES = {"": layouts(ct.c_double), "_f32": layouts(ct.c_float)}
Detail = TYPES[""]["error_detail"]
for suffix, types in TYPES.items():
    for name, kinds, output in PROTOTYPES:
        function = getattr(LIB, "rm_unitary_" + name + suffix)
        function.argtypes = [
            types[k] if k in {"r", "n"} else ct.POINTER(types[k.lstrip("*")])
            for k in kinds.split()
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
        status = LIB.rm_unitary_error_kind(code)
        error = {1: InvalidInputError, 2: NoValueError}.get(status, UnitaryError)
        raise error(code, detail)
