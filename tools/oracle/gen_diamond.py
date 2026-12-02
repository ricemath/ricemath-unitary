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


def qubit(args: list, dtype: type) -> tuple:
    """Return O, X and the float mirror for W = U^dagger V of a row of 16 values."""
    w = f.mul(f.adj(f.to_mat(args[:8], 2)), f.to_mat(args[8:], 2))
    h = (w[0][0] + w[1][1]) / 2
    s = mp.sqrt(h * h - f.det(w))
    o = phase_o([f.arg(h + s), f.arg(h - s)])
    ctype = np.complex64 if dtype is np.float32 else np.complex128
    c = np.array(args[::2]) + 1j * np.array(args[1::2])
    u, v = c[:4].reshape(2, 2), c[4:].reshape(2, 2)
    x = phase_x(list(np.angle(np.linalg.eigvals(u.conj().T @ v))))
    m = u.astype(ctype).conj().T @ v.astype(ctype)
    hh = (m[0, 0] + m[1, 1]) / ctype(2)
    det = m[0, 0] * m[1, 1] - m[0, 1] * m[1, 0]
    t = np.sqrt(hh * hh - det)
    if (np.conj(hh) * t).real < 0:
        t = -t
    l1 = hh + t
    return o, x, phase_float([np.angle(l1), np.angle(det / l1)], dtype)


def row(fn: str, name: str, args: list, dtype: type) -> str:
    """Evaluate O, X and the float mirror and measure the bound (C9)."""
    if fn == "diamond_distance_from_phases":
        o, x, y = phase_o(args), phase_x(args), phase_float(args, dtype)
    else:
        o, x, y = qubit(args, dtype)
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


def main() -> None:
    """Write deterministic float32 and float64 tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(2026)
    pi = float(np.pi)
    cases = []
    for n in (1, 2, 3, 5, 8, 12, 16):
        cases.extend(
            (
                (f"equal{n}", [0.3] * n),
                (f"narrow{n}", rng.uniform(-0.9, 1.6, n).tolist()),
            )
        )
        wide = rng.uniform(-3.0, 3.0, n).tolist()
        if n > 1:
            wide[1] = 7.0
        near = ([0.0, pi - 1e-9] + [0.5] * (n - 2))[:n] if n > 1 else [pi]
        cases.extend(((f"wide{n}", wide), (f"nearpi{n}", near)))
    x = np.array([[0, 1], [1, 0]], dtype=complex)
    z = np.diag([1.0, -1.0]).astype(complex)
    h = np.array([[1, 1], [1, -1]], dtype=complex) / np.sqrt(2)
    eye = np.eye(2, dtype=complex)
    pairs = [("identity", eye, eye), ("x_vs_z", x, z), ("h_vs_i", h, eye)]
    pairs += [
        (f"rz_{t}", np.array(f.g_rz(mp.mpf(t)), dtype=complex), eye)
        for t in (1e-6, 0.5, 3.0, 3.5)
    ]
    for i in range(4):
        b = rng.uniform(-3, 3)
        ry = np.array([[np.cos(b / 2), -np.sin(b / 2)], [np.sin(b / 2), np.cos(b / 2)]])
        r = [np.array(f.g_rz(mp.mpf(q)), dtype=complex) for q in rng.uniform(-3, 3, 5)]
        a = r[0] @ ry @ r[1]
        c = r[2] @ h @ r[3]
        pairs.append((f"random{i}", np.exp(1j * float(r[4][0, 0].real)) * a, c))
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
                row(
                    "diamond_distance_one_qubit",
                    name,
                    [
                        float(np.float32(q))
                        for m in (u, v)
                        for z in m.ravel()
                        for q in (z.real, z.imag)
                    ],
                    dtype,
                )
            )
        bad = [0.0] * 8
        ident = [float(q) for z in eye.ravel() for q in (z.real, z.imag)]
        errors = [
            ("diamond_distance_from_phases", [], "phases"),
            ("diamond_distance_from_phases", [0.0] * 17, "phases"),
            ("diamond_distance_one_qubit", bad + ident, "u"),
            ("diamond_distance_one_qubit", ident + bad, "v"),
        ]
        for value in (float("nan"), float("inf"), -float("inf")):
            errors.extend(
                (
                    ("diamond_distance_from_phases", [0.0, value], "phases"),
                    ("diamond_distance_one_qubit", [value, *ident[1:], *ident], "u"),
                )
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
