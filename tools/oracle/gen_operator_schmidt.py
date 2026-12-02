"""Generate independent operator Schmidt and entropy references, without Rust."""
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


def reshuffle(u: list) -> list:
    """Group the row and column indices of each local operator."""
    return [[u[2*(i//2)+j//2][2*(i%2)+j%2] for j in range(4)] for i in range(4)]


def coefficients(c: list, cos: object, sin: object, sqrt: object) -> list:
    """Expand the commuting Pauli factors and sort their magnitudes."""
    a, b, c = [(cos(v)*cos(v), sin(v)*sin(v)) for v in c]
    return sorted([sqrt(a[0]*b[0]*c[0]+a[1]*b[1]*c[1]),
                   sqrt(a[0]*b[1]*c[1]+a[1]*b[0]*c[0]),
                   sqrt(a[1]*b[0]*c[1]+a[0]*b[1]*c[0]),
                   sqrt(a[1]*b[1]*c[0]+a[0]*b[0]*c[1])], reverse=True)


def row(fn: str, args: list, dtype: type) -> str:
    """Calculate 60-digit O, numpy SVD X, and the C9 float mirror bound."""
    m = mirror.M(dtype)
    if fn == "operator_entanglement":
        u = f.polar(f.to_mat(args, 4))
        r = reshuffle(m.polish(m.mat(args, 4)))
        q = m.mm(r, m.adj(r))
        y = [dtype(1)-sum((m.norm_sqr(z) for line in q for z in line), dtype(0))/dtype(16)]
    else:
        c = list(map(mp.mpf, args))
        u = f.g_can(*c)
        s = coefficients(list(map(dtype, args)), np.cos, np.sin, np.sqrt)
        y = s if fn == "operator_schmidt_from_weyl" else [dtype(1)-sum(
            (v*v*v*v for v in s), dtype(0))]
    r = reshuffle(u)
    q = f.mul(r, f.adj(r))
    entropy = mp.re(1-sum(z*z.conjugate() for line in q for z in line)/16)
    xu = (f.scipy.linalg.polar(np.array(f.to_mat(args, 4), dtype=complex))[0]
          if len(args) == 32 else u)
    singular = np.linalg.svd(np.array(reshuffle(xu), dtype=complex), compute_uv=False)/2
    if fn == "operator_entanglement":
        o, x = [entropy], [1-sum(singular**4)]
    else:
        s = coefficients(list(map(mp.mpf, args)), mp.cos, mp.sin, mp.sqrt)
        assert abs(entropy-(1-sum(v**4 for v in s))) < mp.mpf("1e-50")
        o = s if fn == "operator_schmidt_from_weyl" else [entropy]
        x = singular if fn == "operator_schmidt_from_weyl" else [1-sum(singular**4)]
    scale = max(1, *map(abs, args), *(abs(float(v)) for v in o))
    error = max(abs(float(a)-float(b)) for a, b in zip(y, o, strict=True))
    bound = max(32, 2**math.ceil(math.log2(max(1, 8*error/(np.finfo(dtype).eps*scale)))))
    assert max(abs(float(a)-float(b)) for a, b in zip(o, x, strict=True)) < 1e-6*scale
    fields = [fn, "value", args, "-", o, scale, bound, x]
    return "\t".join(";".join(str(float(v)) for v in z) if isinstance(
        z, (list, np.ndarray)) else str(z) for z in fields)


def main() -> None:
    """Write deterministic f64/f32 tables, including rounded matrices and errors."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    functions = ["operator_schmidt_from_weyl", "operator_entanglement_from_weyl",
                 "operator_entanglement"]
    points = [[0, 0, 0], [mp.pi/4]*3, [mp.pi/4, 0, 0], [1e-7, 0, 0],
              [0.61, 0.32, -0.17], [2.3, -1.2, 0.9]]
    local = f.kron(f.g_rx(mp.mpf("0.37")), f.g_rz(mp.mpf("-0.81")))
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# generator: gen_operator_schmidt.py v1; date {date}; "
                  f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {f.scipy.__version__}"),
                 "# precision: 60 digits; arguments rounded to target precision; operators to f32.",
                 "# O: |y-o| <= k*eps*scale; scale=max(1,max|o|,max|args|).",
                 "# k: power of two >=8*mirror error/(eps*scale), floor 32 (C9).",
                 "# X: numpy reshuffle SVD; |y-x| <= k*eps*scale+|o-x|.",
                 "function\tcase\targs\terror\to\tscale\tk\tx"]
        for c in points:
            args = [float(dtype(v)) for v in c]
            lines.extend(row(fn, args, dtype) for fn in functions[:2])
            u = f.mul(local, f.mul(f.g_can(*map(mp.mpf, args)), f.adj(local)))
            u = [[f.cis(mp.mpf("0.43"))*z for z in line] for line in u]
            a = [float(np.float32(v)) for v in f.flat(u)]
            lines.append(row(functions[2], a, dtype))
        errors = [(fn, [0.0, value, 0.0], "c") for fn in functions[:2]
                  for value in (float("nan"), float("inf"))]
        errors += [(functions[2], [value]+[0.0]*31, "u")
                   for value in (float("nan"), float("inf"), 0.0)]
        lines.extend("\t".join((fn, "error", ";".join(map(str, a)), "InvalidInput:"+name,
                                "-", "-", "-", "-")) for fn, a, name in errors)
        path = pathlib.Path(__file__).resolve().parents[2]/"tests"/"data"
        (path/f"operator_schmidt{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
