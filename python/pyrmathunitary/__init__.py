# Copyright 2026 Kevin J. Rice
"""ricemath-unitary for Python, in f64 and f32: the compiled pyo3 module, else ctypes bindings."""

import importlib
import importlib.metadata
import inspect
import os
from collections.abc import Callable
from types import ModuleType
from typing import Any

from . import _records

_PUBLIC = (
    "ChamberMove ChamberReduction EulerAngles KakDecomposition LocalFactors Mat2 Mat4 "
)
_PUBLIC += "MoveKind SymmetricEigen InvalidInputError LibraryNotFoundError NoValueError UnitaryError"
_ERRORS = ("InvalidInputError", "NoValueError", "UnitaryError")
# Result records of the pyo3 functions, which return plain tuples in the field order.
_RESULTS = {
    "zyz_angles": "EulerAngles",
    "u3_angles": "EulerAngles",
    "zxz_angles": "EulerAngles",
    "symmetric_unitary_eigen": "SymmetricEigen",
    "weyl_chamber": "ChamberReduction",
    "kron_factor": "LocalFactors",
    "kak_decompose": "KakDecomposition",
}


def _load_pyo3() -> ModuleType | None:
    """Return the compiled module, or None when it is absent or disabled for a test."""
    if os.environ.get("PYRMATHUNITARY_NO_PYO3"):
        return None
    try:
        return importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None


def _record(name: str, value: tuple) -> object:
    """Build the public record of a pyo3 result tuple; other results pass unchanged."""
    if name == "ChamberReduction":
        theta, raw, c, moves, count = value
        moves = tuple(
            _records.ChamberMove(_records.MoveKind(k), a, b) for k, a, b in moves
        )
        return _records.ChamberReduction(theta, raw, c, moves, count)
    return _records.RECORDS[name](*value)


def _wrap(function: Callable[..., Any], record: str) -> Callable[..., Any]:
    """Return a function with the signature of a pyo3 function and a public record result."""

    def call(*args: object, **kwargs: object) -> object:
        """Return the public record of the compiled result."""
        return _record(record, function(*args, **kwargs))

    call.__name__ = call.__qualname__ = function.__name__
    call.__doc__ = function.__doc__
    call.__signature__ = inspect.signature(function)  # pyright: ignore[reportFunctionMemberAccess]
    return call


_pyo3 = _load_pyo3()
if _pyo3 is not None:
    BACKEND = "pyo3"
    _names = sorted(
        n
        for n in dir(_pyo3)
        if not n.startswith("_") and n not in _ERRORS and n.islower()
    )
    _EXPORTS = [*_PUBLIC.split(), "__version__", *_names]
    for _name in _PUBLIC.split():
        globals()[_name] = getattr(_pyo3, _name, None) or getattr(_records, _name)
    for _name in _names:
        _record_name = _RESULTS.get(_name.removesuffix("_f32"))
        _function = getattr(_pyo3, _name)
        globals()[_name] = _wrap(_function, _record_name) if _record_name else _function
    __version__ = importlib.metadata.version(__name__)
else:
    from . import _functions, _native

    BACKEND = "ctypes"
    # Exports come from the function table; the stub __init__.pyi declares them for type checkers.
    _EXPORTS = [*_PUBLIC.split(), "__version__"]
    _EXPORTS += [
        entry[0] + suffix for entry in _functions.FUNCTIONS for suffix in _native.TYPES
    ]
    for _name in _EXPORTS:
        if _name != "__version__":
            globals()[_name] = getattr(_functions, _name, None) or getattr(
                _native, _name
            )
    __version__ = _native.LIB.rm_unitary_version().decode()
globals()["__all__"] = _EXPORTS
