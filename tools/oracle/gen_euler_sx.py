"""Generate ZSX/PSX oracle values and numpy circuit residuals, without Rust calls."""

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


def convert(e: list, basis: str, pi: mp.mpf | np.float32 | np.float64) -> list:
    """Convert U3 angles, including Rz sign changes on wrapping."""
    theta, phi, lam, phase = e
    half = type(pi)(0.5)
    phase = (
        phase - (theta + pi) * half if basis == "psx" else phase + (phi + lam) * half + pi * half
    )
    a2 = phi + pi
    if a2 > pi:
        a2 = a2 - 2 * pi
        if basis == "zsx":
            phase = phase + pi
    angles = [a2]
    for a in (theta,):
        if a > 0:
            if basis == "zsx":
                phase = phase + pi
            # A representable interior endpoint avoids a 2*pi jump for tiny angles.
            eps = mp.eps if isinstance(pi, mp.mpf) else np.finfo(type(pi)).eps
            angles.append(max(a - pi, -pi + eps * pi))
        else:
            angles.append(a + pi)
    angles.append(lam)
    while phase > pi:
        phase = phase - 2 * pi
    while phase <= -pi:
        phase = phase + 2 * pi
    return [*angles, phase]


def circuit(basis: str, e: list) -> np.ndarray:
    """Route X: rebuild using numpy complex matrix products in float64."""
    a2, a1, a0, phase = e
    sx = np.array([[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]]) / 2

    z2, z1, z0 = [
        np.diag([1, np.exp(1j * a)]) if basis == "psx" else np.diag(np.exp([-0.5j * a, 0.5j * a]))
        for a in (a2, a1, a0)
    ]
    return np.exp(1j * phase) * (z2 @ sx @ z1 @ sx @ z0)


def inputs() -> list:
    """Named gates, poles, diagonal, and seeded random U3 inputs, rounded to f32."""
    h = 1 / mp.sqrt(2)
    named = [
        *map(f.pauli, range(4)),
        [[h, h], [h, -h]],
        [[1, 0], [0, 1j]],
        [[1, 0], [0, f.cis(mp.pi / 4)]],
    ]
    rows: list = list(zip(("I", "X", "Y", "Z", "H", "S", "T"), map(mp.matrix, named), strict=True))
    rows.extend(
        ("endpoint", mp.matrix(f.g_u3(t, -0.7, 1.2)) * f.cis(mp.mpf(0.4)))
        for t in (0, 1e-7, 1e-3, 0.7, mp.pi - 1e-6, mp.pi)
    )
    rows.append(("diagonal", mp.matrix(f.g_rz(mp.mpf(0.9))) * f.cis(mp.mpf(0.2))))
    for t, p, lam, phase in np.random.default_rng(541).uniform(-3, 3, (5, 4)):
        rows.append(("random", mp.matrix(f.g_u3(abs(t), p, lam)) * f.cis(mp.mpf(phase))))
    return [(name, [float(np.float32(v)) for v in f.flat(u.tolist())]) for name, u in rows]


def main() -> None:
    """Write tables with C9 tolerances measured from an independent numpy mirror."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        eps = float(np.finfo(dtype).eps)
        lines = [
            (
                f"# generator: tools/oracle/gen_euler_sx.py v1; date {date}; "
                f"python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {f.scipy.__version__}"
            ),
            f"# precision: 60 digits; inputs f32; eps {eps}.",
            "# o: a2;a1;a0;phase; args: row-major re;im; error: InvalidInput:u or -.",
            "# O: max |y-o| <= k*eps*scale; scale=max(1,max|o|,max|args|).",
            "# k: power of two >= 8*worst mirror error/(eps*scale) per case; floor 32.",
            "# P: rebuild max complex-entry error <= 128*max(eps,2^-23), for rounded inputs.",
            "# x: numpy max complex-entry norm of rebuilt O circuit minus input; <= 1e-6.",
            "# X: |Rust rebuild residual-x| <= 8*k*eps*scale (five factors and phase).",
            "function\tcase\targs\terror\to\tscale\tk\tx",
        ]
        for basis in ("zsx", "psx"):
            rows, worst = [], {}
            for name, args in inputs():
                o = [float(v) for v in convert(f.euler("u3_angles", args), basis, mp.mpf(mp.pi))]
                k = mirror.M(dtype)
                y = convert(mirror.euler(k, "u3_angles", args), basis, k.pi)
                scale = max(1, *map(abs, o), *map(abs, args))
                err = max(abs(float(a) - b) for a, b in zip(y, o, strict=True))
                assert err < 1e-2, (basis, name, y, o)
                worst[name] = max(worst.get(name, 0), err / (eps * scale))
                u = (np.array(args).reshape(4, 2) @ np.array([1, 1j])).reshape(2, 2)
                x = float(np.max(np.abs(circuit(basis, o) - u)))
                assert x <= 1e-6
                rows.append((name, args, o, scale, x))
            for name, args, o, scale, x in rows:
                k = max(32, 2 ** math.ceil(math.log2(max(1, 8 * worst[name]))))
                lines.append(
                    "\t".join(
                        (
                            basis + "_angles",
                            name,
                            ";".join(map(str, args)),
                            "-",
                            ";".join(map(str, o)),
                            str(scale),
                            str(k),
                            str(x),
                        )
                    )
                )
            for bad in (
                [float("nan"), 0, 0, 0, 0, 0, 1, 0],
                [float("inf"), 0, 0, 0, 0, 0, 1, 0],
                [1.01, 0, 0, 0, 0, 0, 1.01, 0],
            ):
                for source in ("oracle", "mirror"):
                    result = None
                    try:
                        if source == "oracle":
                            f.euler("u3_angles", bad)
                        else:
                            mirror.euler(mirror.M(dtype), "u3_angles", bad)
                    except (f.OracleError, mirror.MirrorError) as error:
                        result = (error.kind, error.name)
                    assert result == ("InvalidInput", "u")
                lines.append(
                    f"{basis}_angles\terror\t{';'.join(map(str, bad))}\tInvalidInput:u\t-\t-\t-\t-"
                )
        (root / f"euler_sx{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
