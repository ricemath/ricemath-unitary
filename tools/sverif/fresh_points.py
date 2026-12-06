"""Fresh oracle points for the SVERIF check: inputs that are not in tests/fixtures/.

Imports the oracle of tools/oracle/formulas.py (route O, mpmath at 60 digits)
and its route X (numpy, scipy). Writes tests/sverif/generated/fresh_points.tsv.
Usage:
    python3 tools/sverif/fresh_points.py [--upstream-src PATH]
"""

import argparse
import datetime as dt
import importlib.util
import math
import pathlib
import sys
from collections.abc import Callable, Iterable

import mpmath
import numpy as np
from numpy.linalg import LinAlgError

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
SEED = 20261206
EPS = 2.0**-52
PI = math.pi


def r32(v: float) -> float:
    """Return the nearest f32 value."""
    return float(np.float32(v))


def fixture_inputs() -> set:
    """Return the (function, rounded args) pairs of both fixture files."""
    seen = set()
    for f in ("values.tsv", "values_f32.tsv"):
        text = (FIX / f).read_text().splitlines()
        lines = [x for x in text if not x.startswith("#")]
        head = lines[0].split("\t")
        for line in lines[1:]:
            r = dict(zip(head, line.split("\t"), strict=False))
            raw = r["args"]
            vals = () if raw == "-" else tuple(r32(float(v)) for v in raw.split(";"))
            seen.add((r["function"], r["ints"], vals))
    return seen


def flat(m: Iterable[Iterable[complex]]) -> list:
    """Flatten a complex matrix to re, im pairs."""
    return [w for row in m for z in row for w in (complex(z).real, complex(z).imag)]


def npc(m: Iterable[Iterable[complex]]) -> np.ndarray:
    """Convert an mpmath matrix to numpy."""
    return np.array([[complex(z) for z in row] for row in m])


class Gen:
    """Draw inputs, runs the oracle and collects rows."""

    def __init__(self) -> None:
        """Load the oracle and the fixture inputs."""
        path = ROOT / "tools" / "oracle" / "formulas.py"
        spec = importlib.util.spec_from_file_location("formulas", path)
        self.F = importlib.util.module_from_spec(spec)
        sys.modules["formulas"] = self.F
        spec.loader.exec_module(self.F)
        self.rng = np.random.default_rng(SEED)
        self.seen = fixture_inputs()
        self.rows: list = []

    def haar(self, n: int) -> np.ndarray:
        """Draw a Haar unitary."""
        re = self.rng.standard_normal((n, n))
        im = self.rng.standard_normal((n, n))
        q, r = np.linalg.qr((re + 1j * im) / math.sqrt(2))
        return q * (np.diag(r) / abs(np.diag(r)))

    def emit(
        self,
        fn: str,
        ints: tuple,
        args: list,
        oracle_fn: Callable[[list], list],
    ) -> None:
        """Run the oracle on rounded args and keep the row if it is fresh."""
        args = [r32(a) for a in args]
        o = [float(v) for v in oracle_fn([mpmath.mpf(a) for a in args])]
        sc = max(1.0, *(abs(v) for v in o), *(abs(a) for a in args))
        if fn == "average_gate_infidelity":
            sc = max(abs(o[0]), EPS)
        try:
            x = self.F.x_route(fn, list(ints), args, EPS)
        except (ValueError, TypeError, ArithmeticError, KeyError, LinAlgError):
            x = None  # route X is a coarse check only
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

    def slices(self) -> None:
        """Fidelity and distance functions for d = 2 and 4."""
        sl = self.F.o_slice
        for d in (2, 4):
            for fn in (
                "process_fidelity",
                "average_gate_fidelity",
                "average_gate_infidelity",
                "frobenius_distance",
                "phase_invariant_distance",
            ):
                for k in range(4):
                    u, v = self.haar(d), self.haar(d)
                    if k == 3:  # nearly phase-equal pair
                        noise = 1e-6 * self.rng.standard_normal((d, d))
                        v = np.linalg.qr(u * np.exp(1j * 0.7) + noise)[0]
                    self.emit(
                        fn, (d,), flat(u) + flat(v), lambda a, fn=fn, d=d: sl(fn, d, a)
                    )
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
            u = left @ npc(F.g_can(*map(mpmath.mpf, c))) @ right
            self.emit(
                "weyl_coordinates",
                (),
                flat(u),
                lambda a: F.weyl_of(F.to_mat(a, 4), EPS),
            )
            self.emit(
                "makhlin_invariants",
                (),
                flat(u),
                lambda a: F.makhlin_of(F.to_mat(a, 4)),
            )
        edge = (mpmath.mpf(PI / 4 - 1e-3), mpmath.mpf(0.3), mpmath.mpf(0.1))
        u = npc(F.g_can(*edge))
        self.emit(
            "weyl_coordinates",
            (),
            flat(u),
            lambda a: F.weyl_of(F.to_mat(a, 4), EPS),
        )
        for fn in ("zyz_angles", "zxz_angles", "u3_angles"):  # Euler angle functions
            for t in (0.5, 1.5, 3.0, 0.05, PI - 0.01):
                p, lam = rng.uniform(-3, 3), rng.uniform(-3, 3)
                u = npc(F.g_u3(mpmath.mpf(t), mpmath.mpf(p), mpmath.mpf(lam)))
                self.emit(fn, (), flat(u), lambda a, fn=fn: F.euler(fn, a, "O"))

    def write(self, upstream: str | None) -> None:
        """Write the tsv file."""
        ver = "none" if not upstream else upstream.rstrip("/").split("/")[-1]
        up = f"numpy {np.__version__} scipy {__import__('scipy').__version__}"
        today = dt.datetime.now(tz=dt.UTC).date()
        head = (
            f"# generator: tools/sverif/fresh_points.py {today} "
            f"mpmath {mpmath.__version__} upstream {up if ver == 'none' else ver}\n"
        )
        lines = [head, "function\tints\targs\to\tscale\tupstream\n"]
        for fn, ints, args, o, sc, x in self.rows:
            cols = [
                fn,
                ";".join(map(str, ints)) or "-",
                ";".join(repr(a) for a in args),
                ";".join(f"{v:.17g}" for v in o),
                repr(sc),
                ";".join(f"{v:.17g}" for v in x) if x else "-",
            ]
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
    for step in (g.gates, g.slices, g.weyl):
        step()
    g.write(opt.upstream_src)
    print(len(g.rows), "rows")


if __name__ == "__main__":
    main()
