# Copyright 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-unitary, in f64 and f32."""

from . import _functions, _native

_PUBLIC = "ChamberMove ChamberReduction EulerAngles KakDecomposition LocalFactors Mat2 Mat4 "
_PUBLIC += (
    "MoveKind SymmetricEigen InvalidInputError LibraryNotFoundError NoValueError UnitaryError"
)
__all__ = [str(n) for n in _PUBLIC.split()] + ["__version__"]
__all__ += [entry[0] + suffix for entry in _functions.FUNCTIONS for suffix in _native.TYPES]
for _name in __all__:
    if _name != "__version__":
        globals()[_name] = getattr(_functions, _name, None) or getattr(_native, _name)
__version__ = _native.LIB.rm_unitary_version().decode()
