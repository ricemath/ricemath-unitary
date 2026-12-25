# pyrmathunitary: notes for Python users

## Two layers: pyo3 and ctypes

The package uses the compiled pyo3 module `pyrmathunitary._native_pyo3` when it is present.
Otherwise it uses the ctypes layer over the C library.
`pyrmathunitary.BACKEND` tells you the layer: `"pyo3"` or `"ctypes"`.
The environment variable `PYRMATHUNITARY_NO_PYO3=1` selects the ctypes layer.

```python
import pyrmathunitary as unitary

print(unitary.BACKEND)
assert unitary.BACKEND in ("pyo3", "ctypes")
```

## Number types

A real argument is a Python `float`, or an `int` that converts to `float`.
A matrix entry is a Python `complex`, or a number that `complex(...)` accepts.
Each function has an `_f32` twin, for example `rx` and `rx_f32`.
An `_f32` function rounds its inputs to f32 and returns the exact f32 values as Python `float` values.

```python
import pyrmathunitary as unitary

assert unitary.rx(1) == unitary.rx(1.0)
c = unitary.makhlin_from_weyl_f32((0.1, 0.2, 0.3))
assert all(isinstance(x, float) for x in c)
```

## Matrices and sequences

`Mat2` and `Mat4` results are tuples of rows of `complex` values.
A matrix input also accepts nested lists and other nested sequences.
A function with the argument `d` takes flat row-major sequences of `d * d` entries, with `1 <= d <= 16`.
The basis order of a two-qubit matrix is `2 q0 + q1`.

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
flat = [x[0][0], x[0][1], x[1][0], x[1][1]]
assert abs(unitary.process_fidelity(2, flat, tuple(flat)) - 1.0) < 1e-12
```

## Buffers

The pyo3 module also reads a flat argument through the buffer protocol.
It accepts a one-dimensional buffer of f64, f32 or unsigned byte items, for example `array.array("d")`.
The items are the real parts of the entries.

```python
import array

import pyrmathunitary as unitary

identity = array.array("d", [1.0, 0.0, 0.0, 1.0])
assert abs(unitary.unitarity_defect(2, identity)) < 1e-12
```

## Result records

A decomposition returns a frozen dataclass, not a tuple.
The records are `EulerAngles`, `SymmetricEigen`, `ChamberMove`, `ChamberReduction`, `MoveKind`, `LocalFactors` and `KakDecomposition`.
`special_unitary` returns a tuple of the matrix and the phase.

```python
import dataclasses

import pyrmathunitary as unitary

angles = unitary.zyz_angles(unitary.rx(0.5))
assert isinstance(angles, unitary.EulerAngles)
assert dataclasses.is_dataclass(angles)
matrix, phase = unitary.special_unitary(unitary.canonical_gate(0.1, 0.2, 0.3))
```

## NaN and infinity

An input that is NaN or infinite raises `InvalidInputError`.
The `reason` field is `must be finite`.

```python
import pyrmathunitary as unitary

try:
    unitary.rx(float("nan"))
except unitary.InvalidInputError as error:
    assert error.reason == "must be finite"
    assert (error.code, error.position, error.name) == (257, 0, "theta")
else:
    raise AssertionError("rx(nan) must fail")
```

## Errors

A failure in the core raises `UnitaryError` or a subclass.
`InvalidInputError` inherits `UnitaryError` and `ValueError`. Its status is 1 (`invalid_input`).
`NoValueError` inherits `UnitaryError` and `ArithmeticError`. Its status is 2.
Each error has the fields `code`, `status`, `status_name`, `position`, `name` and `reason`.
`code` is the C status code: `status + 256 * (position + 1)`, or `status` when the position is not known.
A matrix with a bad shape raises a plain `ValueError` before the core runs.

```python
import pyrmathunitary as unitary

try:
    unitary.zyz_angles([[0, 0, 0]] * 3)
except ValueError as error:
    assert "shape" in str(error)
```

## Keyword arguments

You can give an argument by its name. No argument has a default value.
The `u3` argument `lambda_` has a trailing underscore because `lambda` is a Python keyword.

```python
import pyrmathunitary as unitary

assert unitary.u3(0.1, 0.2, lambda_=0.3) == unitary.u3(0.1, 0.2, 0.3)
```

## Threads and the GIL

You can call the functions from many threads at the same time. The core keeps no state between calls.
The pyo3 module releases the GIL during the core calculation.
The ctypes layer releases the GIL during the C call.
Do not change an input sequence while a call reads it.

## Differences from the Rust API

- Rust functions return a `Result`. Python functions return the value or raise an error.
- The Python name of the f32 form ends with `_f32`. Rust selects the precision through the generic type.
- Python results are `complex`, `float`, tuples and dataclasses.
- Angles and phases are in radians, as in Rust.

## Version

`pyrmathunitary.__version__` is the version of the package. It is the same as the version of the Rust core.

## Source package and free-threaded Python

The source package holds the Rust sources of the core crate, of `capi/` and of `python/pyo3/`, and no built library: the pyo3 module links the C crate as a Rust library and keeps every C export (`python/pyo3/src/keep.rs`, written by `tools/gen_keep.py`), and the ctypes layer loads the C functions from the module file when it finds no other library.
Free-threaded wheels for Python 3.14t are built with `--no-default-features --features free-threaded`, which turns off abi3 and declares the module with `gil_used = false`.
The workflow jobs `sdist` and `freethreaded` upload artifacts named `extra-...`, so the job `publish` does not take them.
