# Install pyrmathunitary

## Install with pip

```sh
pip install pyrmathunitary
```

The package supports Python 3.11 and later (`requires-python = ">=3.11"`).
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and all later Python 3 versions.
The package has no runtime dependency.
You do not need a Rust toolchain to install a wheel.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathunitary
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathunitary
```

## Check the installation

This check imports the package and calls one function of the readme example.

```python
import pyrmathunitary as unitary

gate = unitary.canonical_gate(0.1, 0.2, 0.3)
c = unitary.weyl_coordinates(gate)
print(unitary.__version__, unitary.BACKEND)
print(f"weyl: {c[0]:.6f} {c[1]:.6f} {c[2]:.6f}")
```

The second line of the output is `weyl: 0.300000 0.200000 0.100000`.
`unitary.BACKEND` is `pyo3` for an installed wheel.

## Build from source

Use this procedure when no wheel matches your platform.

1. Install the stable Rust toolchain with `rustup`. The file `rust-toolchain.toml` selects the `stable` channel.
2. Install maturin: `python -m pip install "maturin>=1.9,<2"`.
3. Get the source code of the repository.
4. Build the wheel from the repository root with the command that the gate uses:

```sh
cd python
maturin build --release --locked -o ../target/wheels
```

5. Install the wheel from `target/wheels/`:

```sh
python -m pip install --no-index --find-links target/wheels pyrmathunitary
```

## Use a C library that you built

The package has two layers: the compiled pyo3 module and a ctypes layer.
The ctypes layer calls the C library of the repository (`capi/`).
Set `PYRMATHUNITARY_NO_PYO3=1` to use the ctypes layer.
Build the C library from the repository root:

```sh
cargo build --release -p ricemath-unitary-capi
```

The ctypes layer loads the library in this order:

1. The file in the environment variable `RICEMATH_UNITARY_LIB`, when it is set.
2. The file `pyrmathunitary/_lib/` of the installed package, when it exists.
3. The file in `target/release/` of the repository checkout.

The file name is `libricemath_unitary_capi.so` on Linux and `libricemath_unitary_capi.dylib` on macOS.
On Windows, the file name is `ricemath_unitary_capi.dll`.

```sh
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" PYRMATHUNITARY_NO_PYO3=1 \
  python -c "import pyrmathunitary; print(pyrmathunitary.BACKEND)"
```

When the ctypes layer finds no library, `import pyrmathunitary` raises `LibraryNotFoundError`.
This error inherits `OSError`. Its message has this form:

```text
RICEMATH_UNITARY_LIB=None; wheel library: <package>/_lib/<file>; repository library: <checkout>/target/release/<file>: <reason>
```

## Uninstall

```sh
python -m pip uninstall pyrmathunitary
```
