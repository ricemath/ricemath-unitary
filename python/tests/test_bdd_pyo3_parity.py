# Copyright 2026 Kevin J. Rice
"""Prove the scenarios of features/pyo3_parity.feature: one plain pytest test per scenario.

pytest-bdd is not a tool of this repository. The gate gives the path of the built pyo3 library
in RICEMATH_UNITARY_PYO3.
"""

import array
import ast
import dataclasses
import importlib.util
import inspect
import math
import os
import struct
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest
from pyrmathunitary import _functions as functions
from pyrmathunitary import _native as native

STUBS = Path(__file__).resolve().parents[1] / "pyrmathunitary" / "_native_pyo3.pyi"
NAMES = [entry[0] + suffix for entry in functions.FUNCTIONS for suffix in native.TYPES]
KINDS = {entry[0]: entry[2].split() for entry in functions.FUNCTIONS}


def pyo3_module() -> ModuleType:
    """Load pyrmathunitary._native_pyo3 from the library that the gate built."""
    path = os.environ.get("RICEMATH_UNITARY_PYO3")
    if not path:
        pytest.fail(
            "RICEMATH_UNITARY_PYO3 must name the built pyo3 library (tools/gate.sh)"
        )
    spec = importlib.util.spec_from_file_location("pyrmathunitary._native_pyo3", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


MODULE = pyo3_module() if os.environ.get("RICEMATH_UNITARY_PYO3") else None


def module() -> ModuleType:
    """Return the loaded pyo3 module, or fail when the gate did not build it."""
    if MODULE is None:
        return pyo3_module()
    return MODULE


def shape(function: Callable[..., object]) -> list[tuple[str, Any, Any]]:
    """Return the name, kind and default of each parameter."""
    return [
        (p.name, p.kind, p.default)
        for p in inspect.signature(function).parameters.values()
    ]


def bits(value: object) -> object:
    """Return a value as nested tuples of bit patterns, records as their field tuples."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return bits(dataclasses.astuple(value))
    if isinstance(value, tuple | list):
        return tuple(bits(v) for v in value)
    if isinstance(value, complex):
        return ("complex", struct.pack("<dd", value.real, value.imag))
    if isinstance(value, float):
        return ("float", struct.pack("<d", value))
    if isinstance(value, int):
        return ("int", int(value))
    return value


def outcome(function: Callable[..., object], *arguments: object) -> tuple:
    """Return ('ok', bits) or ('error', class name, status) of one call."""
    try:
        return ("ok", bits(function(*arguments)))
    except (ValueError, TypeError, ArithmeticError, native.UnitaryError) as error:
        return ("error", type(error).__name__, getattr(error, "status", None))
    except module().UnitaryError as error:
        return ("error", type(error).__name__, getattr(error, "status", None))


def ctypes_function(name: str) -> Callable[..., Any]:
    """Return a ctypes function by name; pyright cannot see names made at import time."""
    return getattr(functions, name)


def mat4() -> object:
    """Return a sample two-qubit unitary from the ctypes layer."""
    return ctypes_function("canonical_gate")(0.4, 0.3, 0.1)


def good(kind: str) -> object:
    """Return a valid sample argument of one kind."""
    samples: dict[str, Callable[[], object]] = {
        "r": lambda: 0.3,
        "n": lambda: 2,
        "mat2": lambda: ctypes_function("u3")(0.3, 0.2, 0.1),
        "mat4": mat4,
        "v3": lambda: (0.3, 0.2, 0.1),
        "v4": lambda: (0.1, 0.2, 0.3, -0.6),
        "slice": lambda: [z for row in ctypes_function("rx")(0.3) for z in row],
        "rslice": lambda: [0.1, 0.2, 0.3],
    }
    return samples[kind]()


def good_arguments(name: str) -> list[object]:
    """Return valid sample arguments of one function; kron_factor needs a product of two gates."""
    if name == "kron_factor":
        u3 = ctypes_function("u3")
        return [ctypes_function("kron")(u3(0.3, 0.2, 0.1), u3(0.5, 0.4, 0.2))]
    return [good(k) for k in KINDS[name]]


def bad_cases(name: str) -> list[list[object]]:
    """Return argument lists where each case makes one argument bad."""
    bad: dict[str, list[object]] = {
        "r": [math.nan, math.inf],
        "n": [3, 0],
        "mat2": [((1, 1), (1, 1)), ((1,),), ((math.nan, 0), (0, 1))],
        "mat4": [[[1] * 4] * 4, [[1, 0], [0, 1]], 5],
        "v3": [(math.nan, 0.0, 0.0), (0.1, 0.2)],
        "v4": [(math.nan, 0.0, 0.0, 0.0), (0.1,)],
        "slice": [[1, 2, 3], [math.nan] * 4, [0] * 300],
        "rslice": [[], [math.nan], [0.1] * 17],
    }
    kinds = KINDS[name]
    cases = []
    for index, kind in enumerate(kinds):
        for value in bad[kind]:
            arguments = [good(k) for k in kinds]
            arguments[index] = value
            cases.append(arguments)
    return cases


def test_every_ctypes_name_exists_in_pyo3() -> None:
    """Given both layers, when their public names are compared, then pyo3 has each name."""
    names = set(dir(module()))
    assert len(NAMES) == 2 * len(functions.FUNCTIONS) >= 50
    assert [n for n in NAMES if n not in names] == []
    assert all(callable(getattr(module(), n)) for n in NAMES)


def test_signatures_are_equal() -> None:
    """Given each public function, when both signatures are read, then they are equal."""
    for name in NAMES:
        assert shape(getattr(module(), name)) == shape(getattr(functions, name)), name


def test_f64_and_f32_forms_are_present() -> None:
    """Given each function in f64 and f32 forms, when pyo3 is read, then both forms exist."""
    assert set(native.TYPES) == {"", "_f32"}
    for entry in functions.FUNCTIONS:
        for suffix in native.TYPES:
            assert hasattr(functions, entry[0] + suffix)
            assert hasattr(module(), entry[0] + suffix), entry[0] + suffix


def test_same_bad_input_raises_the_same_error_class() -> None:
    """Given a bad input, when both layers get it, then the class and status are equal."""
    rejected = 0
    for name in NAMES:
        for arguments in bad_cases(name.removesuffix("_f32")):
            expected = outcome(getattr(functions, name), *arguments)
            assert outcome(getattr(module(), name), *arguments) == expected, (
                name,
                arguments,
            )
            rejected += expected[0] == "error"
    assert rejected > 100
    assert issubclass(module().InvalidInputError, ValueError)


def test_buffer_protocol_inputs_give_equal_bits() -> None:
    """Given slices as bytes, array.array and memoryview, when both layers run, then bits agree."""
    samples: list[object] = [
        bytes([1, 0, 0, 1]),
        bytearray([0, 1, 1, 0]),
        array.array("d", [0.6, 0.8, -0.8, 0.6]),
        array.array("f", [0.6, 0.8, -0.8, 0.6]),
        memoryview(bytes([1, 0, 0, 1])),
        memoryview(array.array("d", [0.0, 1.0, 1.0, 0.0])),
        memoryview(array.array("f", [0.8, -0.6, 0.6, 0.8])),
        array.array("i", [1, 0, 0, 1]),
    ]
    for name in NAMES:
        kinds = KINDS[name.removesuffix("_f32")]
        if "slice" not in kinds:
            arguments = good_arguments(name.removesuffix("_f32"))
            expected = outcome(getattr(functions, name), *arguments)
            assert expected[0] == "ok", name
            assert outcome(getattr(module(), name), *arguments) == expected, name
            continue
        for sample in samples:
            arguments = [2, *([sample] * (len(kinds) - 1))]
            expected = outcome(getattr(functions, name), *arguments)
            assert expected[0] == "ok", (name, sample)
            assert outcome(getattr(module(), name), *arguments) == expected, (
                name,
                sample,
            )


def test_stubs_match_the_pyo3_module() -> None:
    """Given the .pyi stubs, when compared with pyo3, then each public name has equal parameters."""
    stubs: dict[str, list[tuple[str, Any, Any]]] = {}
    for node in ast.parse(STUBS.read_text()).body:
        if isinstance(node, ast.FunctionDef):
            arguments = node.args
            defaults = [inspect.Parameter.empty] * (
                len(arguments.args) - len(arguments.defaults)
            ) + [ast.literal_eval(d) for d in arguments.defaults]
            stubs[node.name] = [
                (a.arg, inspect.Parameter.POSITIONAL_OR_KEYWORD, d)
                for a, d in zip(arguments.args, defaults, strict=True)
            ]
    public = [
        n
        for n in dir(module())
        if not n.startswith("_") and inspect.isroutine(getattr(module(), n))
    ]
    assert sorted(public) == sorted(NAMES)
    for name in public:
        assert stubs.get(name) == shape(getattr(module(), name)), name
