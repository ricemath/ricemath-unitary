"""Generate entangling power values without calling Rust."""

import argparse
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f
import mirror

mp = f.mp


def zanardi(u: list) -> mp.mpf:
    """Product-state average linear entropy through reshuffled operator entropies."""
    swap = [[int(j == (0, 2, 1, 3)[i]) for j in range(4)] for i in range(4)]
    entropies = []
    for operator in (u, f.mul(u, swap), swap):
        reshuffled = [
            [operator[2 * i + j][2 * k + ell] for j in range(2) for ell in range(2)]
            for i in range(2)
            for k in range(2)
        ]
        q = f.mul(reshuffled, f.adj(reshuffled))
        purity = f.mul(q, q)
        entropies.append(1 - sum(purity[i][i] for i in range(4)) / 16)
    return mp.re(4 * (entropies[0] + entropies[1] - entropies[2]) / 9)


def row(fn: str, name: str, args: list, dtype: type) -> str:
    """Evaluate O, X and a separate float mirror and measure the bound."""
    k = mirror.M(dtype)
    if fn == "entangling_power_from_weyl":
        a = list(map(mp.mpf, args))
        s = [mp.sin(2 * v) ** 2 for v in a]
        o = 2 * (sum(s) - s[0] * s[1] - s[1] * s[2] - s[2] * s[0]) / 9
        assert abs(o - zanardi(f.g_can(*a))) < mp.mpf("1e-50")
        t = [dtype(np.sin(dtype(2) * dtype(v))) ** dtype(2) for v in args]
        y = dtype(2 / 9) * ((t[0] + t[1] + t[2]) - (t[0] * t[1] + t[1] * t[2] + t[2] * t[0]))
        cs = np.cos(4 * np.array(args))
        x = (3 - cs[0] * cs[1] - cs[1] * cs[2] - cs[2] * cs[0]) / 18
    else:
        u = f.to_mat(args[:32], 4)
        g = f.makhlin_of(u)
        mg = mirror.makhlin(k, args[:32])
        if fn == "entangling_power":
            o = 2 * (1 - mp.sqrt(g[0] ** 2 + g[1] ** 2)) / 9
            # Rounded entries need not be exactly unitary; S agrees to their rounding error.
            assert abs(o - zanardi(u)) < mp.mpf("1e-6")
            y = dtype(2 / 9) * dtype(dtype(1) - np.hypot(mg[0], mg[1]))
            # Independent cosine form from eigenphases in the magic basis.
            q = np.array(f.magic_q(), dtype=complex)
            un = np.array(u, dtype=complex)
            un = f.scipy.linalg.polar(un)[0]
            v = q.conj().T @ un @ q
            phases = np.angle(np.linalg.eigvals(v.T @ v)) / 2
            a, b, c = [(phases[0] + phases[i]) / 2 for i in (1, 2, 3)]
            cs = np.cos(4 * np.array([a, b, c]))
            x = (3 - cs[0] * cs[1] - cs[1] * cs[2] - cs[2] * cs[0]) / 18
        else:
            h = f.makhlin_of(f.to_mat(args[32:64], 4))
            mh = mirror.makhlin(k, args[32:64])
            o = int(max(abs(p - q) for p, q in zip(g, h, strict=True)) <= args[64])
            y = int(max(abs(p - q) for p, q in zip(mg, mh, strict=True)) <= dtype(args[64]))
            assert y == o
            # Independent float64 matrix algebra for both members of the pair.
            invariants = []
            q = np.array(f.magic_q(), dtype=complex)
            for values in (args[:32], args[32:64]):
                un = (np.array(values[::2]) + 1j * np.array(values[1::2])).reshape(4, 4)
                v = q.conj().T @ un @ q
                m = v.T @ v
                d = np.linalg.det(un)
                t = np.trace(m) ** 2
                g1 = t / (16 * d)
                invariants.append(
                    np.array([g1.real, g1.imag, ((t - np.trace(m @ m)) / (4 * d)).real])
                )
            x = int(np.max(np.abs(invariants[0] - invariants[1])) <= args[64])
            assert x == o
    scale = max(1, abs(float(o)), *map(abs, args))
    assert abs(float(x) - float(o)) <= 1e-6 * scale
    units = abs(float(y) - float(o)) / (float(np.finfo(dtype).eps) * scale)
    bound = max(32, 2 ** math.ceil(math.log2(max(1, 8 * units))))
    return "\t".join(
        (
            fn,
            name,
            ";".join(map(str, args)),
            "-",
            str(float(o)),
            str(scale),
            str(bound),
            str(float(x)),
        )
    )


def main() -> None:
    """Write deterministic float32 and float64 fixture tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(1907)
    points = [
        [0, 0, 0],
        [mp.pi / 4, 0, 0],
        [mp.pi / 4] * 3,
        [mp.pi / 4, mp.pi / 4, 0],
        [mp.pi / 8] * 3,
    ]
    points += [[v, 0, 0] for v in (1e-7, 1e-5, 0.01)]
    points += rng.uniform(-0.7, 0.7, (25, 3)).tolist()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            (
                f"# generator: gen_ent_power.py v2; date {date}; "
                f"Python {platform.python_version()};"
                f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {f.scipy.__version__}"
            ),
            "# precision: 60 digits; arguments rounded to f32; bool rows exact.",
            "# O: |y-o| <= k*eps*scale; scale=max(1,|o|,max|args|).",
            "# k: power of two >=8*mirror error/(eps*scale), floor 32 (C9).",
            "# X: |y-x| <= k*eps*scale+|o-x|; S: operator linear entropy.",
            "function\tcase\targs\terror\to\tscale\tk\tx",
        ]
        for i, c in enumerate(points):
            args = [float(np.float32(v)) for v in c]
            lines.append(row("entangling_power_from_weyl", str(i), args, dtype))
            u = f.g_can(*map(mp.mpf, c))
            a = [float(np.float32(v)) for v in f.flat(u)]
            lines.append(row("entangling_power", str(i), a, dtype))
            phase = f.cis(mp.mpf("0.37"))
            local = f.kron(f.g_rx(mp.mpf("0.3")), f.g_rz(mp.mpf("-0.8")))
            v = [[phase * z for z in r] for r in f.mul(local, u)]
            b = [float(np.float32(z)) for z in f.flat(v)]
            lines.append(row("locally_equivalent", "local", a + b + [1e-4], dtype))
            other = f.g_can(mp.mpf("0.13"), mp.mpf("0.21"), mp.mpf("0.32"))
            b = [float(np.float32(z)) for z in f.flat(other)]
            lines.append(row("locally_equivalent", "different", a + b + [1e-4], dtype))
        identity = [float(z) for z in f.flat(f.g_can(0, 0, 0))]
        bad = [0.0] * 32
        errors = [
            ("entangling_power", bad, "u"),
            ("locally_equivalent", bad + bad + [-1], "u"),
            ("locally_equivalent", identity + bad + [-1], "v"),
        ]
        errors.extend(
            ("locally_equivalent", identity + identity + [value], "tol")
            for value in (float("nan"), float("inf"), -1.0)
        )
        for value in (float("nan"), float("inf"), -float("inf")):
            errors.extend(
                (
                    ("entangling_power_from_weyl", [value, 0, 0], "c"),
                    ("entangling_power", [value, *identity[1:]], "u"),
                )
            )
        lines += [
            "\t".join(
                (fn, "error", ";".join(map(str, a)), "InvalidInput:" + name, "-", "-", "-", "-")
            )
            for fn, a, name in errors
        ]
        path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        path.mkdir(exist_ok=True)
        (path / f"ent_power{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
