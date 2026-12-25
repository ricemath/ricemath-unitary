"""Generate canonical fidelity references using independent matrix exponentials."""

import argparse
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f

mp = f.mp
GENERATORS = np.array([f.kron(f.pauli(k), f.pauli(k)) for k in (1, 2, 3)], dtype=complex)


def mirror(args: list[float], dtype: type) -> list:
    """Float mirror in the specified Rust operation order, independent of Rust."""
    a, b, c = [dtype(args[i + 3]) - dtype(args[i]) for i in range(3)]
    sa, sb, sc = np.sin(a), np.sin(b), np.sin(c)
    ca, cb, cc = np.cos(a), np.cos(b), np.cos(c)
    sa2, ca2, sb2, cb2, sc2 = sa * sa, ca * ca, sb * sb, cb * cb, sc * sc
    s = sa2 + ca2 * sb2 + ca2 * cb2 * sc2 - sa2 * sb2 * sc2
    return [
        dtype(4) * (ca * cb * cc),
        dtype(4) * (sa * sb * sc),
        ca * ca * cb * cb * cc * cc + sa * sa * sb * sb * sc * sc,
        dtype(4) * s / dtype(5),
    ]


def main() -> None:
    """Write both deterministic tables; no fixture value is entered by hand."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(2701)
    pairs = [
        ("equal", [0.2, -0.1, 0.3] * 2),
        ("identity", [0.0] * 6),
        ("cnot", [0.0] * 3 + [math.pi / 4, 0.0, 0.0]),
        ("swap", [0.0] * 3 + [math.pi / 4] * 3),
        ("orthogonal", [0.0] * 3 + [math.pi / 2, 0.0, 0.0]),
        ("near", [0.2, -0.1, 0.3, 0.2 + 1e-7, -0.1 + 1e-7, 0.3 + 1e-7]),
        ("tiny", [0.0] * 3 + [1e-12, 0.0, 0.0]),
        ("phase", [0.0] * 3 + [math.pi, 0.0, 0.0]),
    ]
    pairs += [(f"random{i}", rng.uniform(-1, 1, 6).tolist()) for i in range(10)]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        eps = float(np.finfo(dtype).eps)
        lines = [
            (
                f"# generator: gen_canonical_fidelity.py v1; date {date}; "
                f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {f.scipy.__version__}"
            ),
            (
                "# precision: 60 digits; inputs rounded to target type; "
                "O matrix trace; X scipy expm/np.trace."
            ),
            ("# |y-o| <= k*eps*scale; scale=max(1,|o|,max|args|), except infidelity max(|o|,eps)."),
            (
                "# k: power of two >=8*mirror error/(eps*scale), floor 32 (C9); "
                "X bound adds |o-x|; columns re,im,process,infidelity."
            ),
            "function\tcase\targs\terror\to\tx\tscale\tk",
        ]
        for name, inputs in pairs:
            args = [float(dtype(v)) for v in inputs]
            # O: high-precision matrix exponentials and adjoint product.
            u, v = [f.g_can_s(*map(mp.mpf, c)) for c in (args[:3], args[3:])]
            product = f.mul(f.adj(u), v)
            t = sum(product[i][i] for i in range(4))
            p = abs(t) ** 2 / 16
            o = [float(mp.re(t)), float(mp.im(t)), float(p), float(4 * (1 - p) / 5)]
            # X: independent float64 exponentials and numpy trace.
            u, v = [
                f.scipy.linalg.expm(1j * np.einsum("i,ijk->jk", c, GENERATORS))
                for c in (args[:3], args[3:])
            ]
            trace = np.trace(u.conj().T @ v)
            xp = abs(trace) ** 2 / 16
            x = [trace.real, trace.imag, xp, 4 * (1 - xp) / 5]
            y = mirror(args, dtype)
            scale = [max(1, abs(v), *map(abs, args)) for v in o[:3]] + [max(abs(o[3]), eps)]
            assert all(abs(a - b) <= 1e-6 * max(1, abs(a)) for a, b in zip(o, x, strict=True))
            k = [
                max(32, 2 ** math.ceil(math.log2(max(1, 8 * abs(float(a) - b) / (eps * s)))))
                for a, b, s in zip(y, o, scale, strict=True)
            ]
            lines.append(
                "\t".join(
                    [name, ";".join(map(str, args)), "-"]
                    + [";".join(map(str, v)) for v in (o, x, scale, k)]
                )
            )
        for i in range(6):
            args = [0.0] * 6
            args[i] = [float("nan"), float("inf"), -float("inf")][i % 3]
            error = "InvalidInput:" + ("c" if i < 3 else "e")
            lines.append("\t".join(["invalid", ";".join(map(str, args)), error] + ["-"] * 4))
        maximum = float(np.finfo(dtype).max)
        for name, args, error in (
            ("precedence", [0.0, 0.0, float("nan"), float("inf"), 0.0, 0.0], "InvalidInput:c"),
            ("overflow", [-maximum, 0.0, 0.0, maximum, 0.0, 0.0], "NoValue"),
        ):
            lines.append("\t".join([name, ";".join(map(str, args)), error] + ["-"] * 4))
        functions = [
            "canonical_overlap",
            "canonical_process_fidelity",
            "canonical_average_gate_infidelity",
        ]
        lines[5:] = [functions[i % 3] + "\t" + line for i, line in enumerate(lines[5:])]
        path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        path = path / f"canonical_fidelity{suffix}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
