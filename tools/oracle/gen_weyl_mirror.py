"""Generate mirror-gate Weyl coordinates from independent formula and mirror routes."""

import argparse
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f


def swap(dtype: type) -> np.ndarray:
    """Return the two-qubit SWAP permutation."""
    return np.array([[1, 0, 0, 0], [0, 0, 1, 0], [0, 1, 0, 0], [0, 0, 0, 1]], dtype=dtype)


def records(dtype: type) -> list:
    """Yield named, random, face and rounded operators with O and X checks."""
    eps = float(np.finfo(dtype).eps)
    q = np.pi / 4
    names = {"I": [0, 0, 0], "CNOT": [q, 0, 0], "iSWAP": [q, q, 0], "SWAP": [q, q, q]}
    rng = np.random.default_rng(4401)
    points = [(name, np.array(value, dtype=dtype)) for name, value in names.items()]
    for _ in range(8):
        a = rng.uniform(0.25, 0.73)
        b = rng.uniform(0.08, a)
        c = rng.uniform(-b, b)
        points.append(("interior", np.array([a, b, c], dtype=dtype)))
    points.extend(("face", np.array([q - i * eps * 64, 0.2, 0.03], dtype=dtype)) for i in range(4))
    for name, c in points:
        raw = f.g_can(*[f.mp.mpf(float(x)) for x in c])
        dtype_complex = np.complex128 if dtype is np.float64 else np.complex64
        u = np.array([[complex(z) for z in row] for row in raw], dtype=dtype_complex)
        us = u @ swap(dtype)
        um = [[f.mp.mpc(complex(z)) for z in row] for row in us]
        o = f.weyl_of(um, eps)
        x = f.makhlin_s(um)
        y = f.makhlin_weyl(o)
        differences = [abs(a - b) for a, b in zip(x, y, strict=True)]
        if max(differences) > (1e-5 if eps > 1e-10 else 1e-10):
            raise AssertionError((name, x, y))
        yield name, u, c, o


def main() -> None:
    """Write both precision tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            (
                f"# generator: tools/oracle/gen_weyl_mirror.py v1; date {date}; "
                f"python {platform.python_version()}; mpmath {f.mp.__version__}; "
                f"numpy {np.__version__}; scipy {f.scipy.__version__}; "
                f"60 digits; eps {np.finfo(dtype).eps}."
            ),
            "# args: matrix rows are re;im; coordinate rows are c0;c1;c2; o: coordinates.",
            "function\tcase\targs\ttol\terror\to\tscale\tk\tx",
        ]
        for name, u, c, out in records(dtype):
            entries = []
            for z in u.flat:
                entries.extend((z.real, z.imag))
            args = ";".join(str(v) for v in entries)
            coords = ";".join(str(float(v)) for v in out)
            cin = ";".join(str(float(v)) for v in c)
            lines.append(f"mirror_weyl_coordinates\t{name}\t{args}\t-\t-\t{coords}\t1\t8192\t-")
            lines.append(f"mirror_from_weyl\t{name}\t{cin}\t-\t-\t{coords}\t1\t8192\t-")
        bad = ";".join(["1"] + ["0"] * 31)
        lines.append(f"mirror_weyl_coordinates\terror\t{bad}\t-\tInvalidInput:u\t-\t-\t-\t-")
        (root / f"weyl_mirror{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
