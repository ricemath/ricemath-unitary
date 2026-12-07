# Copyright 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-unitary, in f64 and f32."""

from . import _functions, _native

_PUBLIC = "ChamberMove ChamberReduction EulerAngles KakDecomposition LocalFactors Mat2 Mat4 "
_PUBLIC += (
    "MoveKind SymmetricEigen InvalidInputError LibraryNotFoundError NoValueError UnitaryError"
)
# Exports come from the function table; the stub __init__.pyi declares them for type checkers.
_EXPORTS = [*_PUBLIC.split(), "__version__"]
_EXPORTS += [entry[0] + suffix for entry in _functions.FUNCTIONS for suffix in _native.TYPES]
globals()["__all__"] = _EXPORTS
for _name in _EXPORTS:
    if _name != "__version__":
        globals()[_name] = getattr(_functions, _name, None) or getattr(_native, _name)
__version__ = _native.LIB.rm_unitary_version().decode()
