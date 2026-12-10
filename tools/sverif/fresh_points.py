"""Fresh oracle points for the SVERIF check: inputs that are not in tests/fixtures/.

Imports the oracle of tools/oracle/formulas.py (route O, mpmath at 60 digits)
and its route X (numpy, scipy). Writes tests/sverif/generated/fresh_points.tsv.
Usage:
    python3 tools/sverif/fresh_points.py [--upstream-src PATH]
    python3 tools/sverif/fresh_points.py --extensions-only

Extension rows add type, k and case after the original six columns. The k is
measured by the independent float mirror, as in the extension spec generators.
--extensions-only preserves the original-scope rows and records missing oracle
dependencies explicitly; it never calls the library under test.
"""

import argparse
import datetime as dt
import hashlib
import importlib
import importlib.util
import math
import pathlib
import platform
import sys
from collections.abc import Callable, Iterable
from itertools import chain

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
    return [w for row in m for z in row for w in (z.real, z.imag)]


def npc(m: Iterable[Iterable[complex]]) -> np.ndarray:
    """Convert an mpmath matrix to numpy."""
    return np.array([list(row) for row in m], dtype=complex)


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
            for t in (
                rng.uniform(-PI, PI),
                rng.uniform(-PI, PI),
                PI - 1e-3,
                -PI + 1e-3,
                1e-4,
                2 * PI + 0.1,
                *rng.uniform(-PI, PI, 14),
            ):
                self.emit(fn, (), [t], lambda a, fn=fn: gate(fn, a))
        for _ in range(20):
            self.emit("u3", (), list(rng.uniform(-PI, PI, 3)), lambda a: gate("u3", a))
        for t in (
            [0.3, 0.2, 0.1],
            [PI / 4 - 1e-3, 0.5, 0.01],
            [1e-3, 1e-3, 1e-3],
            [PI / 4, PI / 4 - 2e-3, 0.4],
            [1.3, -0.2, 0.7],
            [0.7, 0.6, -0.3],
            [0.4, 0.2, 0.05],
            [PI / 4, 0.1, -0.1],
            [0.9, 0.5, 0.2],
            [0.2, 0.15, -0.1],
            *(list(rng.uniform(0.05, 0.7, 3)) for _ in range(10)),
        ):
            self.emit("canonical_gate", (), t, lambda a: gate("canonical_gate", a))
        for _ in range(10):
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
                for k in range(20):
                    u, v = self.haar(d), self.haar(d)
                    if k % 4 == 3:  # nearly phase-equal pair
                        noise = 1e-6 * self.rng.standard_normal((d, d))
                        w, _, vh = np.linalg.svd(u * np.exp(1j * 0.7) + noise)
                        v = w @ vh  # nearest unitary: keeps the phase relation
                    self.emit(
                        fn, (d,), flat(u) + flat(v), lambda a, fn=fn, d=d: sl(fn, d, a)
                    )
            for fn in ("trace_overlap", "unitarity_defect"):
                for _ in range(10):
                    u, v = self.haar(d), self.haar(d)
                    args = flat(u) + (flat(v) if fn == "trace_overlap" else [])
                    self.emit(fn, (d,), args, lambda a, fn=fn, d=d: sl(fn, d, a))

    def weyl(self) -> None:
        """Weyl coordinates and Makhlin invariants."""
        F, rng = self.F, self.rng
        for _ in range(20):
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
            for t in (
                *(0.5, 1.5, 3.0, 0.05, PI - 0.01, 0.2, 1.0, 2.0, 2.5, 3.1),
                *(0.1, 0.4, 0.8, 1.2, 1.8, 2.2, 2.6, 2.8, 2.9, 3.05),
            ):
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


D2_NEW = (
    "special_unitary",
    "symmetric_unitary_eigen",
    "weyl_chamber",
    "makhlin_from_weyl",
    "kak_decompose",
    "phase_invariant_shift",
)
FIDELITY = ("process_fidelity", "average_gate_fidelity", "average_gate_infidelity")


def d2_line(fn: str, ints: tuple, args: list, o: list, x: list | None) -> str:
    """Return one tsv line of a D2 row (scale as in Gen.emit)."""
    sc = max(1.0, *(abs(v) for v in o), *(abs(a) for a in args))
    cols = [
        fn,
        ";".join(map(str, ints)) or "-",
        ";".join(repr(a) for a in args),
        ";".join(f"{v:.17g}" for v in o),
        repr(sc),
        ";".join(f"{v:.17g}" for v in x) if x else "-",
    ]
    return "\t".join(cols) + "\n"


def d2_rows() -> list:
    """Return the rows of the statements D2.5, D2.7 to D2.10, D2.12, D2.13 and D2.15."""
    g = Gen()
    g.rng = np.random.default_rng(SEED + 2)
    F, rng = g.F, g.rng
    out = []

    def add(fn: str, ints: tuple, args: list, o_fn: Callable, x_fn: Callable | None) -> None:
        a = [r32(v) for v in args]
        o = [float(v) for v in o_fn([mpmath.mpf(v) for v in a])]
        x = x_fn(a) if x_fn else None
        out.append(d2_line(fn, ints, a, o, x))

    def numpy_special(a: list) -> list:
        x = F.np_polar(F.npm(a, 4))
        return F.npflat(x * np.exp(-1j * np.angle(np.linalg.det(x)) / 4))

    def sym_o(a: list) -> list:
        mm = F.to_mat(a, 4)
        s = [[mm[max(i, j)][min(i, j)] for j in range(4)] for i in range(4)]
        return [*F.sym_phases(mm), *F.flat(F.polar(s))]

    def phases_of(u: np.ndarray) -> list:
        x, _ = F.special(F.to_mat([r32(v) for v in flat(u)], 4))
        y = F.to_magic(x)
        return [float(v) for v in F.sym_phases(F.mul(F.tr(y), y))]

    d2_part_a(g, add, numpy_special, sym_o)
    d2_part_b(g, add, phases_of)
    return out


def d2_part_a(g: Gen, add: Callable, numpy_special: Callable, sym_o: Callable) -> None:
    """Add the rows of D2.5 and D2.7."""
    F, rng = g.F, g.rng  # noqa: F841
    for _ in range(10):  # D2.5: det 1 and u / det^(1/4) up to a fourth root of unity
        add(
            "special_unitary",
            (),
            flat(g.haar(4)),
            lambda a: F.flat(F.special(F.to_mat(a, 4))[0]),
            numpy_special,
        )
    for _ in range(10):  # D2.7: m = O0 diag(e^(i p)) O0^T; o = phases, polar factor of m
        q, _r = np.linalg.qr(rng.standard_normal((4, 4)))
        m = q @ np.diag(np.exp(1j * rng.uniform(-3.0, 3.0, 4))) @ q.T
        add(
            "symmetric_unitary_eigen",
            (),
            flat(m),
            sym_o,
            lambda a: F.x_route("symmetric_unitary_eigen", [], a, EPS),
        )


def d2_part_b(g: Gen, add: Callable, phases_of: Callable) -> None:
    """Add the rows of D2.8, D2.10, D2.12, D2.13 and D2.15."""
    F, rng = g.F, g.rng
    for _ in range(20):  # D2.8: the chamber reduction of fresh magic-basis phases
        add("weyl_chamber", (), phases_of(g.haar(4)), lambda a: F.chamber(a, EPS), None)
    for _ in range(20):  # D2.10: invariants from fresh chamber points
        c = sorted(rng.uniform(0.0, PI / 4, 3), reverse=True)
        c[2] *= rng.choice([-1, 1])
        c[1] = max(c[1], abs(c[2]))
        add("makhlin_from_weyl", (), c, F.makhlin_weyl, None)
    for _ in range(20):  # D2.12: fresh SU(4) inputs
        u = g.haar(4)
        u = u / np.linalg.det(u) ** 0.25
        add(
            "kak_decompose",
            (),
            flat(u),
            lambda a: F.weyl_of(F.to_mat(a, 4), EPS),
            lambda a: F.x_route("kak_decompose", [], a, EPS),
        )
    for fn in FIDELITY:  # D2.13: d = 8 (d = 2, 4 are in the original rows)
        for _ in range(20):
            u, v = g.haar(8), g.haar(8)
            add(
                fn,
                (8,),
                flat(u) + flat(v),
                lambda a, fn=fn: F.o_slice(fn, 8, a),
                lambda a, fn=fn: F.x_route(fn, [8], a, EPS),
            )
    for k in range(10):  # D2.15: u and e^(i t) u
        d = (2, 4)[k % 2]
        u, t = g.haar(d), r32(rng.uniform(-PI, PI))
        add("phase_invariant_shift", (d,), [*flat(u), t], lambda _a: [0.0], None)


def numpy_column(fn: str, d: int, a: list, o: float) -> str | None:
    """Return the numpy value (route X) for the rows that had none, or None."""
    n = 2 * d * d
    arr = np.array(a, dtype=np.float64)
    u = (arr[0:n:2] + 1j * arr[1:n:2]).reshape(d, d)
    v = (arr[n::2] + 1j * arr[n + 1 :: 2]).reshape(d, d)
    t = np.trace(u.conj().T @ v)
    w = np.conj(t) / abs(t)
    dd = np.linalg.norm(u - w * v) ** 2
    if fn == "phase_invariant_distance":
        return f"{math.sqrt(dd):.17g}"
    if fn == "average_gate_infidelity" and o > 1e-6:  # near-equal pairs cancel in numpy
        return f"{(dd / 2) * (d + abs(t)) / (d * (d + 1)):.17g}"
    return None


def euler_route_s(lines: list) -> None:
    """D2.9: route S (log and asin forms) agrees with route O on every Euler row."""
    F = Gen().F
    n = 0
    for line in lines:
        f = line.rstrip("\n").split("\t")
        if f[0] in ("zyz_angles", "zxz_angles", "u3_angles"):
            a = [mpmath.mpf(float(v)) for v in f[2].split(";")]
            o, s = F.euler(f[0], a, "O"), F.euler(f[0], a, "S")
            assert max(abs(x - y) for x, y in zip(o, s, strict=True)) < mpmath.mpf(10) ** -40
            n += 1
    assert n >= 60, n


def d2_keep_line(line: str) -> str | None:
    """Return the line to keep for the D2 refresh, or None to drop it."""
    if line.startswith("#"):
        return line
    f = line.rstrip("\n").split("\t")
    if f[0] in D2_NEW or (f[0] in FIDELITY and f[1] == "8"):
        return None
    wanted = ("phase_invariant_distance", *FIDELITY)
    if f[0] in wanted and f[1] in ("2", "4") and f[5] == "-":
        args = [float(v) for v in f[2].split(";")]
        x = numpy_column(f[0], int(f[1]), args, float(f[3].split(";")[0]))
        if x:
            f[5] = x
            return "\t".join(f) + "\n"
    return line


def d2_only() -> None:
    """Replace the D2 rows of the tsv file; every other row stays as it is."""
    kept = (d2_keep_line(x) for x in OUT.read_text().splitlines(keepends=True))
    keep = [x for x in kept if x is not None]
    keep.extend(d2_rows())
    euler_route_s(keep)
    OUT.write_text("".join(keep))


EXTENSIONS = {
    "gates2": ("rxx", "ryy", "rzz", "cphase", "fsim", "controlled"),
    "euler_other": ("xyx_angles", "xzx_angles", "yzy_angles"),
    "euler_sx": ("zsx_angles", "psx_angles"),
    "diamond": ("diamond_distance_from_phases", "diamond_distance_one_qubit"),
    "canonical_fidelity": (
        "canonical_overlap",
        "canonical_process_fidelity",
        "canonical_average_gate_infidelity",
    ),
    "ent_power": (
        "entangling_power_from_weyl",
        "entangling_power",
        "locally_equivalent",
    ),
    "operator_schmidt": (
        "operator_schmidt_from_weyl",
        "operator_entanglement_from_weyl",
        "operator_entanglement",
    ),
    "synthesis": ("three_cnot_angles", "three_cnot_circuit", "synthesize"),
    "weyl_mirror": ("mirror_from_weyl", "mirror_weyl_coordinates"),
    "weyl_class": ("cnot_count_from_weyl", "cnot_count", "is_perfect_entangler"),
}


def extension_values(modules: dict, fn: str, a: list, dtype: type) -> tuple:
    """Evaluate independent definition modules; return O, scale and mirror-derived k."""
    f = modules["gates2"]
    eps = float(np.finfo(dtype).eps)
    if fn in EXTENSIONS["gates2"]:
        o = f.oracle(fn, a, "O")
        y = f.mirror(fn, a, dtype)
        scale = max(1, *map(abs, a), *map(abs, o))
        units = max(abs(float(v) - float(w)) for v, w in zip(o, y, strict=True)) / (
            eps * scale
        )
        return o, scale, max(32, 2 ** math.ceil(math.log2(max(1, 8 * units))))
    for group in ("diamond", "ent_power", "operator_schmidt", "synthesis"):
        if fn in EXTENSIONS[group]:
            module = modules[group]
            raw = (
                module.row(fn, a, dtype)
                if group == "operator_schmidt"
                else module.row(fn, "fresh", a, dtype)
            )
            fields = raw.split("\t")
            return (
                [float(v) for v in fields[4].split(";")],
                float(fields[5]),
                float(fields[6]),
            )
    return extension_special(modules, fn, a, dtype)


def extension_special(modules: dict, fn: str, a: list, dtype: type) -> tuple:
    """Evaluate Euler, canonical, mirror and classification definitions."""
    formulas = modules["canonical_fidelity"].f
    mp = formulas.mp
    eps = float(np.finfo(dtype).eps)
    if fn in EXTENSIONS["euler_other"]:
        module = modules["euler_other"]
        w = module.CLIFFORDS[fn[:3]]
        v = [
            p / (2 if fn == "xzx_angles" else 4)
            for p in formulas.flat(
                formulas.mul(
                    w, formulas.mul(formulas.check_unitary("u", a, 2), formulas.adj(w))
                )
            )
        ]
        o = formulas.euler("zxz_angles", v)
        y = module.mirrored(fn[:3], a, dtype)
    elif fn in EXTENSIONS["euler_sx"]:
        module = modules["euler_sx"]
        o = module.convert(formulas.euler("u3_angles", a), fn[:3], +mp.pi)
        mirror = importlib.import_module("mirror")
        y = module.convert(
            mirror.euler(mirror.M(dtype), "u3_angles", a), fn[:3], dtype(np.pi)
        )
    elif fn in EXTENSIONS["canonical_fidelity"]:
        u, v = [formulas.g_can_s(*map(mp.mpf, c)) for c in (a[:3], a[3:])]
        product = formulas.mul(formulas.adj(u), v)
        trace = sum(product[i][i] for i in range(4))
        values = [
            mp.re(trace),
            mp.im(trace),
            abs(trace) ** 2 / 16,
            4 * (1 - abs(trace) ** 2 / 16) / 5,
        ]
        rounded = modules["canonical_fidelity"].mirror(a, dtype)
        indices = {
            "canonical_overlap": (0, 1),
            "canonical_process_fidelity": (2,),
            "canonical_average_gate_infidelity": (3,),
        }[fn]
        o, y = [values[i] for i in indices], [rounded[i] for i in indices]
    elif fn in EXTENSIONS["weyl_mirror"]:
        u = formulas.g_can(*map(mp.mpf, a)) if len(a) == 3 else formulas.to_mat(a, 4)
        swap = modules["weyl_mirror"].swap(np.float64).tolist()
        o = formulas.weyl_of(formulas.mul(u, swap), eps)
        return o, max(1, *map(abs, a)), 8192
    else:
        module = modules["weyl_class"]
        c = (
            formulas.weyl_of(formulas.to_mat(a[:32], 4), eps)
            if fn == "cnot_count"
            else a[:3]
        )
        if fn == "is_perfect_entangler":
            x, y, z = [2 * mp.mpf(v) for v in c]
            o = [
                int(
                    module.margin_of([x - y + z, x + y - z, -x - y - z, -x + y + z])
                    >= 0
                )
            ]
        else:
            o = [module.count(c, mp.mpf(a[-1]), mp.mpf(float(dtype(np.pi / 4))))]
        return o, 1, 32
    scale = max(1, *map(abs, a), *(abs(float(v)) for v in o))
    if fn == "canonical_average_gate_infidelity":
        scale = max(abs(float(o[0])), eps)
    units = max(abs(float(v) - float(w)) for v, w in zip(o, y, strict=True)) / (
        eps * scale
    )
    return o, scale, max(32, 2 ** math.ceil(math.log2(max(1, 8 * units))))


def extension_input(formulas: object, rng: object, group: str, fn: str, i: int) -> list:
    """Draw seeded inputs independently of the crate and the original fixtures."""
    c = sorted(rng.uniform(0.09, 0.70, 3), reverse=True)
    c[2] *= (-1) ** i
    unitary = flat(npc(formulas.g_can(*map(mpmath.mpf, c))))
    qubit = flat(npc(formulas.g_u3(*map(mpmath.mpf, rng.uniform(0.2, 2.7, 3)))))
    a = c
    if group == "gates2":
        a = (
            qubit
            if fn == "controlled"
            else list(rng.uniform(-3, 3, 2 if fn == "fsim" else 1))
        )
    elif group in ("euler_other", "euler_sx"):
        a = qubit
    elif group == "diamond":
        a = (
            list(rng.uniform(-2, 2, 5))
            if fn.endswith("phases")
            else qubit + flat(npc(formulas.g_rx(mpmath.mpf(rng.uniform(0.2, 2)))))
        )
    elif group == "canonical_fidelity":
        a = c + list(rng.uniform(-0.6, 0.6, 3))
    elif fn == "locally_equivalent":
        a = (
            unitary
            + (
                unitary
                if i % 2
                else flat(npc(formulas.g_can(*map(mpmath.mpf, [0.71, 0.31, 0.11]))))
            )
            + [0.001]
        )
    elif fn in (
        "entangling_power",
        "operator_entanglement",
        "synthesize",
        "mirror_weyl_coordinates",
    ):
        a = unitary
    elif fn == "cnot_count":
        a = [*unitary, 0.001]
    elif fn == "cnot_count_from_weyl":
        a = [*c, 0.001]
    elif fn == "three_cnot_circuit":
        a = [PI / 2 - 2 * c[2], 2 * c[0] - PI / 2, PI / 2 - 2 * c[1]]
    return a


def extensions() -> None:
    """Assemble extension rows before writing, preserving original-scope references.

    Missing source dependencies produce explicit SKIPPED records, never substitute values.
    Numerical failures propagate without replacing the existing reference file.
    """
    original = OUT.read_text().splitlines()
    base = [
        line
        for line in original
        if not line.startswith(("# extension", "# SKIPPED"))
        and (
            line.startswith("#")
            or line.split("\t")[0] not in set(chain.from_iterable(EXTENSIONS.values()))
        )
    ]
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    metadata = (
        f"# extension generator v1; seed {SEED + 3}; Python {platform.python_version()}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; 60 digits"
    )
    try:
        modules = {name: importlib.import_module(f"gen_{name}") for name in EXTENSIONS}
    except ModuleNotFoundError as error:
        lines = [
            metadata,
            *(
                f"# SKIPPED {fn}: source unavailable: {error.name} "
                f"required by tools/oracle/gen_{group}.py"
                for group, names in EXTENSIONS.items()
                for fn in names
            ),
        ]
    else:
        lines = [metadata + f"; scipy {importlib.import_module('scipy').__version__}"]
        for path in [
            ROOT / "tools" / "oracle" / f"gen_{name}.py" for name in EXTENSIONS
        ]:
            lines.append(
                f"# extension source {path.relative_to(ROOT)} sha256 "
                f"{hashlib.sha256(path.read_bytes()).hexdigest()}"
            )
        rng = np.random.default_rng(SEED + 3)
        formulas = modules["canonical_fidelity"].f
        mpmath.mp.dps = 60
        # Ten fresh interior points per function; edges have separately named Rust checks.
        for group, names in EXTENSIONS.items():
            for fn in names:
                for i in range(10):
                    a = extension_input(formulas, rng, group, fn, i)
                    a = [r32(v) for v in a]
                    for dtype, ty in ((np.float64, "f64"), (np.float32, "f32")):
                        o, scale, k = extension_values(modules, fn, a, dtype)
                        fields = [
                            fn,
                            "-",
                            ";".join(map(repr, a)),
                            ";".join(str(float(v)) for v in o),
                            str(float(scale)),
                            "-",
                            ty,
                            str(k),
                            f"fresh{i}",
                        ]
                        lines.append("\t".join(fields))
    source_paths = [ROOT / "tools" / "oracle" / f"gen_{name}.py" for name in EXTENSIONS]
    source_paths += [
        ROOT / "tools" / "oracle" / name for name in ("formulas.py", "mirror.py")
    ]
    for path in source_paths:
        marker = f"# extension source {path.relative_to(ROOT)} sha256 "
        if not any(line.startswith(marker) for line in lines):
            lines.append(marker + hashlib.sha256(path.read_bytes()).hexdigest())
    # No partial generated table is written if an oracle fails.
    OUT.write_text("\n".join(base + lines) + "\n")


def main() -> None:
    """Draw the points, run the oracle, write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--extensions-only", action="store_true")
    ap.add_argument("--d2-only", action="store_true")
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    if opt.d2_only:
        d2_only()
        return
    if opt.extensions_only:
        extensions()
        return
    g = Gen()
    for step in (g.gates, g.slices, g.weyl):
        step()
    g.write(opt.upstream_src)
    extensions()
    print(len(g.rows), "original-scope rows plus extension records")


if __name__ == "__main__":
    main()
