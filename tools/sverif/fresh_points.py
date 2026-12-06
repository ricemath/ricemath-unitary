"""Fresh oracle points for the SVERIF check: inputs that are not in tests/fixtures/.

Imports the oracle of tools/oracle/formulas.py (route O, mpmath at 60 digits) and its route X
(numpy, scipy). Writes tests/sverif/generated/fresh_points.tsv. Usage:
    python3 tools/sverif/fresh_points.py [--upstream-src PATH]
"""

import argparse
import datetime
import importlib.util
import math
import pathlib
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
SEED = 20261206
EPS = 2.0 ** -52


def load(name: str):
    """Load a module of tools/oracle by path."""
    path = ROOT / "tools" / "oracle" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def r32(v: float) -> float:
    """Return the nearest f32 value."""
    return float(np.float32(v))


def fixture_inputs() -> set:
    """The (function, rounded args) pairs of both fixture files."""
    seen = set()
    for f in ("values.tsv", "values_f32.tsv"):
        lines = [x for x in (FIX / f).read_text().splitlines() if not x.startswith("#")]
        head = lines[0].split("\t")
        for line in lines[1:]:
            r = dict(zip(head, line.split("\t")))
            vals = () if r["args"] == "-" else tuple(r32(float(v)) for v in r["args"].split(";"))
            seen.add((r["function"], r["ints"], vals))
    return seen


def main() -> None:
    """Draw the points, run the oracle, write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    F = load("formulas")
    rng = np.random.default_rng(SEED)
    seen = fixture_inputs()

    def haar(n):
        z = (rng.standard_normal((n, n)) + 1j * rng.standard_normal((n, n))) / math.sqrt(2)
        q, r = np.linalg.qr(z)
        return q * (np.diag(r) / abs(np.diag(r)))

    def flat(m):
        return [float(w) for row in m for z in row for w in (complex(z).real, complex(z).imag)]

    def npc(m):
        return np.array([[complex(z) for z in row] for row in m])

    def can(a, b, c):
        return npc(F.g_can(mp.mpf(a), mp.mpf(b), mp.mpf(c)))

    rows = []

    def add(fn, ints, args, o, scale, x):
        args = [r32(a) for a in args]
        if (fn, ";".join(map(str, ints)) or "-", tuple(args)) in seen:
            return False
        rows.append((fn, ints, args, o, scale, x))
        return True

    def emit(fn, ints, args, oracle_fn, scale=None):
        args = [r32(a) for a in args]
        o = [float(v) for v in oracle_fn([mp.mpf(a) for a in args])]
        sc = max(1.0, max(abs(v) for v in o), max(abs(a) for a in args))
        if fn == "average_gate_infidelity":
            sc = max(abs(o[0]), EPS)
        try:
            x = F.x_route(fn, list(ints), args, EPS)
        except Exception:  # noqa: BLE001 - route X is a coarse check only
            x = None
        add(fn, ints, args, o, sc, x)

    pi = math.pi
    for fn in ("rx", "ry", "rz"):
        for t in (rng.uniform(-pi, pi), rng.uniform(-pi, pi), pi - 1e-3, -pi + 1e-3,
                  1e-4, 2 * pi + 0.1):
            emit(fn, (), [t], lambda a, fn=fn: F.o_gate(fn, a))
    for _ in range(5):
        emit("u3", (), list(rng.uniform(-pi, pi, 3)), lambda a: F.o_gate("u3", a))
    for t in ([0.3, 0.2, 0.1], [pi / 4 - 1e-3, 0.5, 0.01], [1e-3, 1e-3, 1e-3],
              [pi / 4, pi / 4 - 2e-3, 0.4], [1.3, -0.2, 0.7]):
        emit("canonical_gate", (), t, lambda a: F.o_gate("canonical_gate", a))
    for _ in range(4):
        a, b = haar(2), haar(2)
        emit("kron", (), flat(a) + flat(b), lambda x: F.o_gate("kron", x))

    for d in (2, 4):
        for fn in ("process_fidelity", "average_gate_fidelity", "average_gate_infidelity",
                   "frobenius_distance", "phase_invariant_distance"):
            for k in range(4):
                u = haar(d)
                if k == 3:
                    v = u * np.exp(1j * 0.7) + 1e-6 * rng.standard_normal((d, d))
                    v = np.linalg.qr(v)[0]
                else:
                    v = haar(d)
                emit(fn, (d,), flat(u) + flat(v), lambda a, fn=fn, d=d: F.o_slice(fn, d, a))
        for fn in ("trace_overlap", "unitarity_defect"):
            for _ in range(3):
                u = haar(d)
                v = haar(d)
                args = flat(u) + (flat(v) if fn == "trace_overlap" else [])
                emit(fn, (d,), args, lambda a, fn=fn, d=d: F.o_slice(fn, d, a))

    def u3m(t, p, l):
        return npc(F.g_u3(mp.mpf(t), mp.mpf(p), mp.mpf(l)))

    for _ in range(5):
        c = [rng.uniform(0, pi / 4), rng.uniform(0, pi / 4), rng.uniform(0, pi / 4)]
        c.sort(reverse=True)
        c[2] *= rng.choice([-1, 1])
        c[1] = max(c[1], abs(c[2]))
        u = np.kron(haar(2), haar(2)) @ can(*c) @ np.kron(haar(2), haar(2))
        emit("weyl_coordinates", (), flat(u), lambda a: F.weyl_of(F.to_mat(a, 4), EPS))
        emit("makhlin_invariants", (), flat(u), lambda a: F.makhlin_of(F.to_mat(a, 4)))
    u = can(pi / 4 - 1e-3, 0.3, 0.1)
    emit("weyl_coordinates", (), flat(u), lambda a: F.weyl_of(F.to_mat(a, 4), EPS))
    for fn in ("zyz_angles", "zxz_angles", "u3_angles"):
        for t in (0.5, 1.5, 3.0, 0.05, pi - 0.01):
            u = u3m(t, rng.uniform(-3, 3), rng.uniform(-3, 3))
            emit(fn, (), flat(u), lambda a, fn=fn: F.euler(fn, a, "O"))

    ver = "none" if not opt.upstream_src else opt.upstream_src.rstrip("/").split("/")[-1]
    up = f"numpy {np.__version__} scipy {__import__('scipy').__version__}"
    with OUT.open("w") as f:
        f.write(f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
                f"mpmath {mp.__version__} upstream {up if ver == 'none' else ver}\n")
        f.write("function\tints\targs\to\tscale\tupstream\n")
        for fn, ints, args, o, sc, x in rows:
            f.write("\t".join([fn, ";".join(map(str, ints)) or "-",
                               ";".join(repr(a) for a in args),
                               ";".join(f"{v:.17g}" for v in o), repr(sc),
                               ";".join(f"{v:.17g}" for v in x) if x else "-"]) + "\n")
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
