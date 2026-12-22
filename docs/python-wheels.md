# pyrmathunitary wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds one wheel for each platform in this table.
It uses the maturin module. On Linux it builds inside a manylinux or musllinux image.

| Job name | Runner | Wheel platform tag | Python tag |
|---|---|---|---|
| `linux-x86_64` | `ubuntu-24.04` | `manylinux_*_x86_64` | `cp311-abi3` |
| `linux-aarch64` | `ubuntu-24.04-arm` | `manylinux_*_aarch64` | `cp311-abi3` |
| `linux-i686` | `ubuntu-24.04` | `manylinux_*_i686` | `cp311-abi3` |
| `musllinux-x86_64` | `ubuntu-24.04` | `musllinux_*_x86_64` | `cp311-abi3` |
| `musllinux-aarch64` | `ubuntu-24.04-arm` | `musllinux_*_aarch64` | `cp311-abi3` |
| `macos-x86_64` | `macos-15-intel` | `macosx_*_x86_64` | `cp311-abi3` |
| `macos-arm64` | `macos-15` | `macosx_*_arm64` | `cp311-abi3` |
| `windows-x64` | `windows-2025` | `win_amd64` | `cp311-abi3` |
| `windows-arm64` | `windows-11-arm` | `win_arm64` | `cp311-abi3` |

The macOS jobs set a minimum macOS version in the workflow. maturin selects the other platform tags.

## Contents of a wheel

- The compiled pyo3 module `pyrmathunitary._native_pyo3` (`_native_pyo3.abi3.so`, or `_native_pyo3.pyd` on Windows).
- The Python files of the ctypes layer: `__init__.py`, `_functions.py`, `_native.py` and `_records.py`.
- The marker file `py.typed` and the type stubs `__init__.pyi` and `_native_pyo3.pyi`.

The pyo3 module contains the Rust core. The maturin wheel does not contain the C library of `capi/`.
The ctypes layer needs that library. See [Use a C library that you built](python-install.md#use-a-c-library-that-you-built).

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow runs `maturin build` only. It does not build a source distribution.
To build from source, see [Build from source](python-install.md#build-from-source).

## How the workflow runs

A push of a tag that starts with `v` starts the workflow. You can also start it by hand (`workflow_dispatch`).
For each platform, the workflow installs the wheel and runs `python/tests/test_replay.py` with the pyo3 module.
This test compares the results with the fixture results of the Rust core.
The workflow keeps the wheels as workflow artifacts with the name `wheels-<job name>`.
The workflow does not send a wheel to a package index, and it uses no secret.
