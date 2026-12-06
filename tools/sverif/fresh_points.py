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
EPS = 2.0**-52
PI = math.pi


def load(name: str):
    """Load a module of tools/oracle by path."""
    path = ROOT / "tools" / "oracle" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError(name)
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


def flat(m) -> list:
    """Flatten a complex matrix to re, im pairs."""
    return [float(w) for row in m for z in row for w in (complex(z).real, complex(z).imag)]


def npc(m):
    """Convert an mpmath matrix to numpy."""
    return np.array([[complex(z) for z in row] for row in m])


class Gen:
    """Draws inputs, runs the oracle and collects rows."""

    def __init__(self) -> None:
        """Load the oracle and the fixture inputs."""
        self.F = load("formulas")
        self.rng = np.random.default_rng(SEED)
        self.seen = fixture_inputs()
        self.rows: list = []

    def haar(self, n):
        """Draw a Haar unitary."""
        re = self.rng.standard_normal((n, n))
        im = self.rng.standard_normal((n, n))
        q, r = np.linalg.qr((re + 1j * im) / math.sqrt(2))
        return q * (np.diag(r) / abs(np.diag(r)))

    def can(self, a, b, c):
        """Canonical gate matrix."""
        return npc(self.F.g_can(mp.mpf(a), mp.mpf(b), mp.mpf(c)))

    def emit(self, fn, ints, args, oracle_fn):
        """Run the oracle on rounded args and keep the row if it is fresh."""
        args = [r32(a) for a in args]
        o = [float(v) for v in oracle_fn([mp.mpf(a) for a in args])]
        sc = max(1.0, max(abs(v) for v in o), max(abs(a) for a in args))
        if fn == "average_gate_infidelity":
            sc = max(abs(o[0]), EPS)
        try:
            x = self.F.x_route(fn, list(ints), args, EPS)
        except Exception:  # noqa: BLE001 - route X is a coarse check only
            x = None
        if (fn, ";".join(map(str, ints)) or "-", tuple(args)) not in self.seen:
            self.rows.append((fn, ints, args, o, sc, x))

    def gates(self) -> None:
        """Single gates, canonical and kron."""
        gate, rng = self.F.o_gate, self.rng
        for fn in ("rx", "ry", "rz"):
            for t in (rng.uniform(-PI, PI), rng.uniform(-PI, PI), PI - 1e-3, -PI + 1e-3,
                      1e-4, 2 * PI + 0.1):
                self.emit(fn, (), [t], lambda a, fn=fn: gate(fn, a))
        for _ in range(5):
            self.emit("u3", (), list(rng.uniform(-PI, PI, 3)), lambda a: gate("u3", a))
        for t in ([0.3, 0.2, 0.1], [PI / 4 - 1e-3, 0.5, 0.01], [1e-3, 1e-3, 1e-3],
                  [PI / 4, PI / 4 - 2e-3, 0.4], [1.3, -0.2, 0.7]):
            self.emit("canonical_gate", (), t, lambda a: gate("canonical_gate", a))
        for _ in range(4):
            a, b = self.haar(2), self.haar(2)
            self.emit("kron", (), flat(a) + flat(b), lambda x: gate("kron", x))

    def pair(self, k, d):
        """Return a unitary pair; the fourth pair is nearly phase-equal."""
        u = self.haar(d)
        if k == 3:
            v = u * np.exp(1j * 0.7) + 1e-6 * self.rng.standard_normal((d, d))
            return u, np.linalg.qr(v)[0]
        return u, self.haar(d)

    def slices(self) -> None:
        """Fidelity and distance functions for d = 2 and 4."""
        sl = self.F.o_slice
        for d in (2, 4):
            for fn in ("process_fidelity", "average_gate_fidelity", "average_gate_infidelity",
                       "frobenius_distance", "phase_invariant_distance"):
                for k in range(4):
                    u, v = self.pair(k, d)
                    self.emit(fn, (d,), flat(u) + flat(v), lambda a, fn=fn, d=d: sl(fn, d, a))
            for fn in ("trace_overlap", "unitarity_defect"):
                for _ in range(3):
                    u, v = self.haar(d), self.haar(d)
                    args = flat(u) + (flat(v) if fn == "trace_overlap" else [])
                    self.emit(fn, (d,), args, lambda a, fn=fn, d=d: sl(fn, d, a))

    def weyl(self) -> None:
        """Weyl coordinates and Makhlin invariants."""
        F, rng = self.F, self.rng
        for _ in range(5):
            c = sorted(rng.uniform(0, PI / 4, 3), reverse=True)
            c[2] *= rng.choice([-1, 1])
            c[1] = max(c[1], abs(c[2]))
            left = np.kron(self.haar(2), self.haar(2))
            right = np.kron(self.haar(2), self.haar(2))
            u = left @ self.can(*c) @ right
            self.emit("weyl_coordinates", (), flat(u), lambda a: F.weyl_of(F.to_mat(a, 4), EPS))
            self.emit("makhlin_invariants", (), flat(u), lambda a: F.makhlin_of(F.to_mat(a, 4)))
        u = self.can(PI / 4 - 1e-3, 0.3, 0.1)
        self.emit("weyl_coordinates", (), flat(u), lambda a: F.weyl_of(F.to_mat(a, 4), EPS))

    def euler(self) -> None:
        """Euler angle functions."""
        F, rng = self.F, self.rng
        for fn in ("zyz_angles", "zxz_angles", "u3_angles"):
            for t in (0.5, 1.5, 3.0, 0.05, PI - 0.01):
                p, lam = rng.uniform(-3, 3), rng.uniform(-3, 3)
                u = npc(F.g_u3(mp.mpf(t), mp.mpf(p), mp.mpf(lam)))
                self.emit(fn, (), flat(u), lambda a, fn=fn: F.euler(fn, a, "O"))

    def write(self, upstream) -> None:
        """Write the tsv file."""
        ver = "none" if not upstream else upstream.rstrip("/").split("/")[-1]
        up = f"numpy {np.__version__} scipy {__import__('scipy').__version__}"
        head = (f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
                f"mpmath {mp.__version__} upstream {up if ver == 'none' else ver}\n")
        lines = [head, "function\tints\targs\to\tscale\tupstream\n"]
        for fn, ints, args, o, sc, x in self.rows:
            cols = [fn, ";".join(map(str, ints)) or "-", ";".join(repr(a) for a in args),
                    ";".join(f"{v:.17g}" for v in o), repr(sc),
                    ";".join(f"{v:.17g}" for v in x) if x else "-"]
            lines.append("\t".join(cols) + "\n")
        OUT.write_text("".join(lines))


def main() -> None:
    """Draw the points, run the oracle, write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    g = Gen()
    for step in (g.gates, g.slices, g.weyl, g.euler):
        step()
    g.write(opt.upstream_src)
    print(len(g.rows), "rows")


if __name__ == "__main__":
    main()
