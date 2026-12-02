# Copyright 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-unitary, in f64 and f32."""

from . import _functions, _native

__all__ = [
    "ChamberMove",
    "ChamberReduction",
    "EulerAngles",
    "InvalidInputError",
    "KakDecomposition",
    "LibraryNotFoundError",
    "LocalFactors",
    "Mat2",
    "Mat4",
    "MoveKind",
    "NoValueError",
    "SymmetricEigen",
    "UnitaryError",
    "__version__",
] + [entry[0] + suffix for entry in _native.GATES for suffix in _native.TYPES]
for _name in __all__:
    if _name != "__version__":
        globals()[_name] = getattr(_functions, _name, None) or getattr(_native, _name)
__version__ = _native.LIB.rm_unitary_version().decode()
