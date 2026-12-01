"""Generate additional Euler bases, independently of the Rust implementation."""
import argparse
import importlib
import math
import pathlib
import platform
import sys
import warnings

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f
import mirror

# Oracle dependencies and 60-digit precision are initialized by formulas.
mp = f.mp
scipy = f.scipy
Rotation = importlib.import_module("scipy.spatial.transform").Rotation

BASES = ("xyx", "xzx", "yzy")
PAULI = np.array([[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]])


def mirrored(basis: str, args: list, dtype: type) -> list:
    """Own numpy mirror of the Pauli-coordinate rotation followed by ZXZ extraction."""
    k = mirror.M(dtype)
    u = k.check_unitary("u", args, 2)
    a, b, c, d = u[0][0], u[0][1], u[1][0], u[1][1]
    t, x = k.scale(k.add(a, d), k.half), k.scale(k.add(b, c), k.half)
    y, z = k.scale(k.mul_i(k.sub(b, c)), k.half), k.scale(k.sub(a, d), k.half)
    outer, middle, third = {"xyx": (x, y, z), "xzx": (x, z, k.scale(y, -k.one)),
                            "yzy": (y, z, x)}[basis]
    v = [[k.add(t, outer), k.sub(middle, k.mul_i(third))],
         [k.add(middle, k.mul_i(third)), k.sub(t, outer)]]
    return mirror.euler(k, "zxz_angles", [p for row in v for q in row for p in q])


def main() -> None:
    """Write both tables; k is measured solely from the numpy mirror."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        eps = float(np.finfo(dtype).eps)
        lines = [(f"# generator: tools/oracle/gen_euler_other.py v1; date {date}; "
                  f"python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 f"# precision: 60 digits; inputs f32; eps {eps}; O/S agree at 1e-50.",
                 "# o: theta;phi;lambda;phase; args: row-major re;im; error: InvalidInput:u or -.",
                 "# O: max |y-o| <= k*eps*scale; scale=max(1,max|o|,max|args|).",
                 "# k: power of two >= 8*worst mirror error/(eps*scale) per basis/case; floor 32.",
                 "# P: rebuild max complex-entry error <= 128*max(eps,2^-23), for rounded inputs.",
                 "# x: scipy SO(3) theta; |y.theta-x| <= k*eps*scale+|o.theta-x|; - at poles.",
                 "function\tcase\targs\terror\to\tscale\tk\tx"]
        for basis in BASES:
            z, o = mp.mpf(0), mp.mpf(1)
            h = 1 / mp.sqrt(2)
            named = [mp.eye(2), mp.matrix([[z, o], [o, z]]), mp.matrix([[z, -1j], [1j, z]]),
                     mp.matrix([[o, z], [z, -o]]), mp.matrix([[h, h], [h, -h]]),
                     mp.matrix([[o, z], [z, 1j]]), mp.matrix([[o, z], [z, f.cis(mp.pi/4)]])]
            rows = [(name, u) for name, u in zip(("I", "X", "Y", "Z", "H", "S", "T"), named, strict=True)]
            gates = {"x": f.g_rx, "y": f.g_ry, "z": f.g_rz}
            a, b = gates[basis[0]], gates[basis[1]]
            rows.extend(("endpoint", mp.matrix(a(mp.mpf(-0.7))) * mp.matrix(b(t))
                         * mp.matrix(a(mp.mpf(1.2))) * f.cis(mp.mpf(0.4)))
                        for t in (0, 1e-7, 1e-3, 0.7, mp.pi-1e-6, mp.pi))
            rows.append(("diagonal", mp.matrix(f.g_rz(mp.mpf(0.9))) * f.cis(mp.mpf(0.2))))
            rng = np.random.default_rng(541)
            for _ in range(5):
                t, p, lam, phase = rng.uniform(0.2, 2.8, 4)
                rows.append(("random", mp.matrix(a(p)) * mp.matrix(b(t))
                             * mp.matrix(a(lam)) * f.cis(phase)))
            inputs = [(name, [float(np.float32(v)) for z in u for v in (mp.re(z), mp.im(z))])
                    for name, u in rows]
            rows, worst = [], {}
            for name, args in inputs:
                # Exact Clifford conjugation; unnormalized W avoids square roots.
                ws = {"xyx": [[1+1j, 1+1j], [-1+1j, 1-1j]],
                      "xzx": [[1, 1], [1, -1]],
                      "yzy": [[1-1j, -1-1j], [1-1j, 1+1j]]}
                w = ws[basis]
                v = [p / (2 if basis == "xzx" else 4) for p in
                     f.flat(f.mul(w, f.mul(f.check_unitary("u", args, 2), f.adj(w))))]
                o, s = f.euler("zxz_angles", v), f.euler("zxz_angles", v, "S")
                if max(abs(p-q) for p, q in zip(o, s, strict=True)) > mp.mpf("1e-50"):
                    msg = "O/S disagreement"
                    raise ValueError(msg)
                back = f.euler_rebuild("zxz_angles", o)
                if max(abs(p-q) for p, q in zip(f.flat(back), v, strict=True)) > mp.mpf("1e-6"):
                    msg = "Oracle rebuild disagrees"
                    raise ValueError(msg)
                expected = [float(p) for p in o]
                scale = max(1, *map(abs, expected), *map(abs, args))
                pairs = zip(mirrored(basis, args, dtype), expected, strict=True)
                err = max(abs(float(p)-q) for p, q in pairs)
                worst[name] = max(worst.get(name, 0), err / (eps*scale))
                rows.append((name, args, expected, scale))
            for name, args, o, scale in rows:
                k = max(32, 2 ** math.ceil(math.log2(max(1, 8*worst[name]))))
                # Route X: scipy intrinsic Euler angle of the SO(3) image, away from poles.
                x = "-"
                if 1e-5 < o[0] < math.pi-1e-5:
                    u, _ = scipy.linalg.polar(
                        (np.array(args).reshape(4, 2) @ np.array([1, 1j])).reshape(2, 2))
                    r = np.array([[np.trace(p @ u @ q @ u.conj().T).real / 2
                                   for q in PAULI] for p in PAULI])
                    with warnings.catch_warnings():
                        warnings.simplefilter("error")
                        theta = float(Rotation.from_matrix(r).as_euler(basis.upper())[1])
                    if abs(theta-o[0]) > 1e-6 * max(1, abs(o[0])):
                        msg = "SO(3) theta disagrees"
                        raise ValueError(msg)
                    x = str(theta)
                lines.append("\t".join((basis+"_angles", name, ";".join(map(str, args)), "-",
                                        ";".join(map(str, o)), str(scale), str(k),
                                        x)))
            bads = ([float("nan"), 0, 0, 0, 0, 0, 1, 0],
                    [float("inf"), 0, 0, 0, 0, 0, 1, 0], [1.01, 0, 0, 0, 0, 0, 1.01, 0])
            lines.extend(f"{basis}_angles\terror\t{';'.join(map(str, bad))}"
                         "\tInvalidInput:u\t-\t-\t-\t-" for bad in bads)
        (root / f"euler_other{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
