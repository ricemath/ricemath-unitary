"""Generate independent three-CNOT synthesis references without calling Rust."""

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


def row(fn: str, name: str, a: list, dtype: type) -> str:
    """Compute independent O/X references and C9 bounds from rounded arithmetic."""
    k = mirror.M(dtype)
    if fn == "three_cnot_angles":
        c = list(map(mp.mpf, a))
        o = [mp.pi / 2 - 2 * c[2], 2 * c[0] - mp.pi / 2, mp.pi / 2 - 2 * c[1]]
        x = [np.pi / 2 - 2 * a[2], 2 * a[0] - np.pi / 2, np.pi / 2 - 2 * a[1]]
        y = [k.pi2 - k.t(2) * k.t(a[2]), k.t(2) * k.t(a[0]) - k.pi2, k.pi2 - k.t(2) * k.t(a[1])]
    elif fn == "synthesize":
        o = f.polar(f.to_mat(a, 4))
        o = f.flat([[f.cis(-mp.pi / 4) * z for z in r] for r in o])
        raw = np.array(a[::2]) + 1j * np.array(a[1::2])
        x = f.flat((np.exp(-1j * np.pi / 4) * f.scipy.linalg.polar(raw.reshape(4, 4))[0]).tolist())
        y = o
    else:
        t = list(map(mp.mpf, a))
        one = f.pauli(0)
        c12 = [[int(j == (0, 1, 3, 2)[i]) for j in range(4)] for i in range(4)]
        c21 = [[int(j == (0, 3, 2, 1)[i]) for j in range(4)] for i in range(4)]
        product = f.kron(one, f.g_rz(mp.pi / 2))
        for gate in (
            c21,
            f.kron(f.g_rz(t[0]), f.g_ry(t[1])),
            c12,
            f.kron(one, f.g_ry(t[2])),
            c21,
            f.kron(f.g_rz(-mp.pi / 2), one),
        ):
            product = f.mul(product, gate)
        o = f.flat(product)
        # Independent numpy products in float64 (X) and rounded arithmetic (mirror).
        products = []
        for precision in (np.float64, dtype):
            rotations = []
            for axis, value in (
                ("z", np.pi / 2),
                ("z", a[0]),
                ("y", a[1]),
                ("y", a[2]),
                ("z", -np.pi / 2),
            ):
                half = precision(value) * precision(0.5)
                co, si = np.cos(half), np.sin(half)
                rotations.append(
                    np.array(
                        [[co, -si], [si, co]]
                        if axis == "y"
                        else [[co - 1j * si, 0], [0, co + 1j * si]],
                        dtype=np.complex64 if precision is np.float32 else np.complex128,
                    )
                )
            eye = np.eye(2, dtype=precision)
            raw = np.kron(eye, rotations[0])
            for gate in (
                np.array(c21, dtype=precision),
                np.kron(rotations[1], rotations[2]),
                np.array(c12, dtype=precision),
                np.kron(eye, rotations[3]),
                np.array(c21, dtype=precision),
                np.kron(rotations[4], eye),
            ):
                raw = raw @ gate
            products.append(raw)
        raw, rounded = products
        c = [(a[1] + np.pi / 2) / 2, (np.pi / 2 - a[2]) / 2, (np.pi / 2 - a[0]) / 2]
        h = sum(v * np.kron(f.pauli(j), f.pauli(j)) for j, v in enumerate(c, 1))
        canonical = f.scipy.linalg.expm(1j * h)
        phase = np.vdot(canonical, raw) / 4
        assert np.max(np.abs(raw - phase * canonical)) < 1e-12
        x, y = f.flat(raw.tolist()), f.flat(rounded.tolist())
    scale = max(1, *map(abs, a), *(abs(float(v)) for v in o))
    units = max(abs(float(v) - float(w)) for v, w in zip(y, o, strict=True))
    units /= float(k.eps) * scale
    bound = max(256 if fn == "synthesize" else 32, 2 ** math.ceil(math.log2(max(1, 8 * units))))
    assert max(abs(float(v) - float(w)) for v, w in zip(o, x, strict=True)) < 1e-6 * scale
    fields = [
        fn,
        name,
        ";".join(map(str, a)),
        "-",
        ";".join(str(float(v)) for v in o),
        str(scale),
        str(bound),
        ";".join(str(float(v)) for v in x),
    ]
    return "\t".join(fields)


def main() -> None:
    """Write deterministic named, random chamber, rounded and invalid-input cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(3107)
    points = [
        ("identity", [0] * 3),
        ("CNOT", [mp.pi / 4, 0, 0]),
        ("iSWAP", [mp.pi / 4, mp.pi / 4, 0]),
        ("SWAP", [mp.pi / 4] * 3),
        ("B", [mp.pi / 4, mp.pi / 8, 0]),
    ]
    for i in range(5):
        c = sorted(rng.uniform(0, np.pi / 4, 3), reverse=True)
        c[2] *= (-1) ** i
        points.append((f"random{i}", c))
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            (
                f"# generator: gen_synthesis.py v1; date {date}; "
                f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {f.scipy.__version__}"
            ),
            "# precision: 60 digits; all inputs rounded to f32 in both files.",
            "# args/o/x: semicolon numbers; matrices: row-major re,im pairs.",
            "# O: max|y-o| <= k*eps*scale; scale=max(1,max|args|,max|o|).",
            "# k: power of two >=8*mirror error units, floor32; KAK rebuild budget256.",
            "# X: max|y-x| <= k*eps*scale+max|o-x|; errors: InvalidInput:name.",
            "function\tcase\targs\terror\to\tscale\tk\tx",
        ]
        for name, c in points:
            a = [float(np.float32(v)) for v in c]
            t = [
                float(np.float32(v))
                for v in (np.pi / 2 - 2 * a[2], 2 * a[0] - np.pi / 2, np.pi / 2 - 2 * a[1])
            ]
            u = f.mul(
                f.kron(f.g_rx(mp.mpf("0.37")), f.g_rz(mp.mpf("-0.81"))), f.g_can(*map(mp.mpf, a))
            )
            u = f.mul(u, f.kron(f.g_ry(mp.mpf("0.23")), f.g_rx(mp.mpf("0.61"))))
            u = [[f.cis(mp.mpf("0.41")) * z for z in r] for r in u]
            for fn, args in (
                ("three_cnot_angles", a),
                ("three_cnot_circuit", t),
                ("synthesize", [float(np.float32(v)) for v in f.flat(u)]),
            ):
                lines.append(row(fn, name, args, dtype))
        for fn, arg, size in (
            ("three_cnot_angles", "c", 3),
            ("three_cnot_circuit", "angles", 3),
            ("synthesize", "u", 32),
        ):
            for pos in range(3):
                for bad in (float("nan"), float("inf"), -float("inf")):
                    a = [0.0] * size
                    a[pos] = bad
                    lines.append(
                        "\t".join(
                            [
                                fn,
                                "nonfinite",
                                ";".join(map(str, a)),
                                f"InvalidInput:{arg}",
                                "-",
                                "-",
                                "-",
                                "-",
                            ]
                        )
                    )
        lines.append(
            "synthesize\tnonunitary\t" + ";".join(["0.0"] * 32) + "\tInvalidInput:u\t-\t-\t-\t-"
        )
        path = (
            pathlib.Path(__file__).resolve().parents[2]
            / "tests"
            / "data"
            / f"synthesis{suffix}.tsv"
        )
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
