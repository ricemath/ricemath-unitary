"""Generate diamond-norm distance values of two unitary channels without calling Rust."""

import argparse
import itertools
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f

mp = f.mp


def phase_o(phases: list) -> mp.mpf:
    """Route O: sort mod 2 pi, largest circular gap g, arc a = 2 pi - g, 2 sin(a/2) or 2."""
    tau = 2 * mp.pi
    r = sorted(mp.mpf(p) - tau * mp.floor(mp.mpf(p) / tau) for p in phases)
    gap = max([r[0] + tau - r[-1]] + [b - a for a, b in itertools.pairwise(r)])
    arc = tau - gap
    return 2 * mp.sin(arc / 2) if arc < mp.pi else mp.mpf(2)


def phase_float(phases: list, dtype: type) -> float:
    """Float mirror of the method in the precision of the crate."""
    tau = dtype(2 * np.pi)
    r = sorted(dtype(p) - tau * np.floor(dtype(p) / tau) for p in phases)
    gap = max([r[0] + tau - r[-1]] + [b - a for a, b in itertools.pairwise(r)])
    arc = tau - gap
    return float(dtype(2) * np.sin(arc / dtype(2))) if arc < dtype(np.pi) else 2.0


def phase_x(phases: list) -> float:
    """Route X: numpy angles of unit numbers and the gap rule."""
    a = np.sort(np.angle(np.exp(1j * np.array(phases, dtype=float))))
    gap = max(np.max(np.diff(a)) if len(a) > 1 else 0.0, a[0] + 2 * np.pi - a[-1])
    arc = 2 * np.pi - gap
    return float(2 * np.sin(arc / 2)) if arc < np.pi else 2.0


def mats(args: list) -> tuple:
    """Build the two 2 x 2 matrices of a row, as mpmath matrices and numpy arrays."""
    z = [mp.mpc(args[i], args[i + 1]) for i in range(0, 16, 2)]
    um, vm = mp.matrix(2, 2), mp.matrix(2, 2)
    for k in range(4):
        um[k // 2, k % 2], vm[k // 2, k % 2] = z[k], z[4 + k]
    c = np.array(args[::2]) + 1j * np.array(args[1::2])
    return um, vm, c[:4].reshape(2, 2), c[4:].reshape(2, 2)


def qubit_o(args: list) -> mp.mpf:
    """Route O: eigenvalues of W = U^dagger V by trace and determinant, then the phase form."""
    um, vm, _, _ = mats(args)
    w = um.H * vm
    h = (w[0, 0] + w[1, 1]) / 2
    det = w[0, 0] * w[1, 1] - w[0, 1] * w[1, 0]
    s = mp.sqrt(h * h - det)
    return phase_o([mp.arg(h + s), mp.arg(h - s)])


def qubit_x(args: list) -> float:
    """Route X: numpy.linalg.eigvals of W and the gap rule on numpy angles."""
    _, _, u, v = mats(args)
    return phase_x(list(np.angle(np.linalg.eigvals(u.conj().T @ v))))


def qubit_float(args: list, dtype: type) -> float:
    """Float mirror: W in the working precision, eigenphases by trace and determinant."""
    ctype = np.complex64 if dtype is np.float32 else np.complex128
    _, _, u, v = mats(args)
    u, v = u.astype(ctype), v.astype(ctype)
    w = u.conj().T @ v
    h = (w[0, 0] + w[1, 1]) / ctype(2)
    det = w[0, 0] * w[1, 1] - w[0, 1] * w[1, 0]
    s = np.sqrt(h * h - det)
    if (np.conj(h) * s).real < 0:
        s = -s
    l1 = h + s
    l2 = det / l1
    return phase_float([np.angle(l1), np.angle(l2)], dtype)


def row(fn: str, name: str, args: list, dtype: type) -> str:
    """Evaluate O, X and the float mirror and measure the bound (C9)."""
    if fn == "diamond_distance_from_phases":
        o, x, y = phase_o(args), phase_x(args), phase_float(args, dtype)
    else:
        o, x, y = qubit_o(args), qubit_x(args), qubit_float(args, dtype)
    scale = max(1, abs(float(o)), *map(abs, args))
    assert abs(x - float(o)) <= 1e-6 * scale, (fn, name, x, o)
    units = abs(y - float(o)) / (float(np.finfo(dtype).eps) * scale)
    bound = max(32, 2 ** math.ceil(math.log2(max(1, 8 * units))))
    return "\t".join(
        (
            fn,
            name,
            ";".join(map(repr, args)),
            "-",
            str(float(o)),
            str(scale),
            str(bound),
            str(x),
        )
    )


def flat(m: np.ndarray) -> list:
    """Row-major re, im pairs of a numpy matrix, rounded to float32."""
    return [float(np.float32(t)) for z in m.ravel() for t in (z.real, z.imag)]


def rz(t: float) -> np.ndarray:
    """Return the z rotation by t."""
    return np.diag([np.exp(-0.5j * t), np.exp(0.5j * t)])


def main() -> None:
    """Write deterministic float32 and float64 tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(2026)
    pi = float(np.pi)
    cases = []
    for n in (1, 2, 3, 5, 8, 12, 16):
        cases.append((f"equal{n}", [0.3] * n))
        cases.append((f"narrow{n}", rng.uniform(-0.9, 1.6, n).tolist()))
        wide = rng.uniform(-3.0, 3.0, n).tolist()
        if n > 1:
            wide[1] = 7.0
        cases.append((f"wide{n}", wide))
        cases.append(
            (f"nearpi{n}", ([0.0, pi - 1e-9] + [0.5] * (n - 2))[:n] if n > 1 else [pi])
        )
    x = np.array([[0, 1], [1, 0]], dtype=complex)
    z = np.diag([1.0, -1.0]).astype(complex)
    h = np.array([[1, 1], [1, -1]], dtype=complex) / np.sqrt(2)
    eye = np.eye(2, dtype=complex)
    pairs = [("identity", eye, eye), ("x_vs_z", x, z), ("h_vs_i", h, eye)]
    pairs += [(f"rz_{t}", rz(t), eye) for t in (1e-6, 0.5, 3.0, 3.5)]
    for i in range(4):
        t, b = rng.uniform(-3, 3, 2)
        ry = np.array([[np.cos(b / 2), -np.sin(b / 2)], [np.sin(b / 2), np.cos(b / 2)]])
        a = rz(t) @ ry @ rz(rng.uniform(-3, 3))
        c = rz(rng.uniform(-3, 3)) @ h @ rz(rng.uniform(-3, 3))
        pairs.append((f"random{i}", np.exp(1j * rng.uniform(-3, 3)) * a, c))
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            (
                f"# generator: gen_diamond.py v1; date {date}; Python {platform.python_version()};"
                f" mpmath {mp.__version__}; numpy {np.__version__}"
            ),
            "# precision: 60 digits; arguments rounded to f32; phases or re;im pairs of U then V.",
            "# O: |y-o| <= k*eps*scale; scale=max(1,|o|,max|args|).",
            "# k: power of two >=8*mirror error/(eps*scale), floor 32 (C9).",
            "# X: |y-x| <= k*eps*scale+|o-x|; x from numpy angles and eigvals.",
            "function\tcase\targs\terror\to\tscale\tk\tx",
        ]
        for name, ph in cases:
            args = [float(np.float32(p)) for p in ph]
            lines.append(row("diamond_distance_from_phases", name, args, dtype))
        for name, u, v in pairs:
            lines.append(
                row("diamond_distance_one_qubit", name, flat(u) + flat(v), dtype)
            )
        bad = [0.0] * 8
        ident = flat(eye)
        errors = [
            ("diamond_distance_from_phases", [], "phases"),
            ("diamond_distance_from_phases", [0.0] * 17, "phases"),
            ("diamond_distance_one_qubit", bad + ident, "u"),
            ("diamond_distance_one_qubit", ident + bad, "v"),
        ]
        for value in (float("nan"), float("inf"), -float("inf")):
            errors.append(("diamond_distance_from_phases", [0.0, value], "phases"))
            errors.append(
                ("diamond_distance_one_qubit", [value, *ident[1:], *ident], "u")
            )
        lines += [
            "\t".join(
                (
                    fn,
                    "error",
                    ";".join(map(str, a)) or "-",
                    "InvalidInput:" + name,
                    "-",
                    "-",
                    "-",
                    "-",
                )
            )
            for fn, a, name in errors
        ]
        path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        path.mkdir(exist_ok=True)
        (path / f"diamond{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
