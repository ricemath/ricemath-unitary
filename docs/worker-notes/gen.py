import re, sys
sys.path.insert(0, "tools")
import check_pages as cp

W = "docs/worker-notes/"
ft = open("docs/pages/functions.md", encoding="utf-8").read()
dump = {}
for l in open(W + "dump.txt"):
    _, n, o = l.rstrip("\n").split("\t")
    dump[n] = o
secs = {}
for h, body in cp.sections(ft):
    d = {}
    for key in ("In plain words", "Inputs", "Result", "It fails when", "Method"):
        m = re.search(r"\*\*" + key + r":\*\*(.*?)(?=\n\n|\Z)", body, re.S)
        d[key] = " ".join(m.group(1).split()) if m else ""
    secs[h.strip().strip("`")] = d
GATE = "my $g = rx(0.5);"
U4 = "my $u = canonical_gate(0.25, 0.125, 0.0625);"
H2 = "my $h = ry(0.25);"
P4 = 'printf "%.6f %.6f %.6f %.6f\\n", @{ $r->{m} }[0 .. 3];'
P1 = 'printf "%.6f\\n", $r;'
P3 = 'printf "%.6f %.6f %.6f\\n", @{$r};'
PE = 'printf "%.6f %.6f %.6f %.6f\\n", @{$r}{qw(theta phi lambda phase)};'
F = {}
ORDER = []


def add(n, args, uses, setup, call, pr):
    F[n] = (args, uses, setup, call, pr)
    ORDER.append(n)


add("rx", [("theta", "angle")], ["rx"], [], "rx(0.5)", P4)
add("ry", [("theta", "angle")], ["ry"], [], "ry(0.25)", P4)
add("rz", [("theta", "angle")], ["rz"], [], "rz(0.5)", P4)
add("u3", [("theta", "angle"), ("phi", "angle"), ("lambda", "angle")], ["u3"], [], "u3(0.5, 0.25, 0.125)", P4)
add("canonical_gate", [("a", "angle"), ("b", "angle"), ("c", "angle")], ["canonical_gate"], [], "canonical_gate(0.25, 0.125, 0.0625)", P4)
add("kron", [("a", "Mat2"), ("b", "Mat2")], ["rx", "ry", "kron"], [GATE, H2], "kron($g, $h)", P4)
add("special_unitary", [("u", "Mat4")], ["canonical_gate", "special_unitary"], [U4], "special_unitary($u)", 'printf "%.6f %.6f %.6f %.6f %.6f\\n", $r->{g}, @{ $r->{x}{m} }[0 .. 3];')
add("magic_basis", [("u", "Mat4")], ["canonical_gate", "magic_basis"], [U4], "magic_basis($u)", P4)
add("from_magic_basis", [("y", "Mat4")], ["canonical_gate", "magic_basis", "from_magic_basis"], [U4], "from_magic_basis(magic_basis($u))", P4)
add("symmetric_unitary_eigen", [("m", "Mat4")], ["canonical_gate", "magic_basis", "symmetric_unitary_eigen"], [U4], "symmetric_unitary_eigen(magic_basis($u))", 'printf "%.6f %.6f %.6f %.6f\\n", @{ $r->{phases} };')
add("unitarity_defect", [("d", "dim"), ("u", "Slice")], ["rx", "unitarity_defect"], [GATE], "unitarity_defect(2, $g->{m})", P1)
add("trace_overlap", [("d", "dim"), ("u", "Slice"), ("v", "Slice")], ["rx", "ry", "trace_overlap"], [GATE, H2], "trace_overlap(2, $g->{m}, $h->{m})", 'printf "%.6f %.6f\\n", $r->{re}, $r->{im};')
for n in ("process_fidelity", "average_gate_fidelity", "average_gate_infidelity", "frobenius_distance", "phase_invariant_distance"):
    add(n, [("d", "dim"), ("u", "Slice"), ("v", "Slice")], ["rx", "ry", n], [GATE, H2], n + "(2, $g->{m}, $h->{m})", P1)
for n in ("zyz_angles", "u3_angles", "zxz_angles"):
    add(n, [("u", "Mat2")], ["rx", n], [GATE], n + "($g)", PE)
add("weyl_chamber", [("phases", "R4")], ["weyl_chamber"], [], "weyl_chamber([0.4, 0.1, -0.2, -0.3])", 'printf "%.6f %.6f %.6f %d\\n", @{ $r->{c} }, $r->{count};')
for n in ("weyl_coordinates", "makhlin_invariants"):
    add(n, [("u", "Mat4")], ["canonical_gate", n], [U4], n + "($u)", P3)
add("makhlin_from_weyl", [("c", "R3")], ["makhlin_from_weyl"], [], "makhlin_from_weyl([0.25, 0.125, 0.0625])", P3)
add("kak_decompose", [("u", "Mat4")], ["canonical_gate", "kak_decompose"], [U4], "kak_decompose($u)", 'printf "%.6f %.6f %.6f %.6f\\n", $r->{phase}, @{ $r->{c} };')
add("kron_factor", [("u", "Mat4")], ["rx", "ry", "kron", "kron_factor"], [GATE, H2, "my $v = kron($g, $h);"], "kron_factor($v)", 'printf "%.6f %.6f %.6f\\n", $r->{phase}, @{ $r->{a} }[0, 1];')
ARG = {
    "angle": ("number", "radians", "finite (not NaN, not infinite)"),
    "Mat2": ("hash reference", "none", "finite; unitary within 2^-10"),
    "Mat4": ("hash reference", "none", "finite; unitary within 2^-10"),
    "R3": ("array reference", "radians", "3 finite numbers"),
    "R4": ("array reference", "radians", "4 finite numbers"),
    "dim": ("integer", "none", "1 to 16; the matrices must hold d*d entries"),
    "Slice": ("array reference", "none", "2*d*d finite numbers; unitary within 2^-10"),
}
MEAN = {
    ("theta", "angle"): "The turn angle.", ("phi", "angle"): "The second angle.",
    ("lambda", "angle"): "The third angle.", ("a", "angle"): "The first Weyl coordinate.",
    ("b", "angle"): "The second Weyl coordinate.", ("c", "angle"): "The third Weyl coordinate.",
    ("a", "Mat2"): "The gate for the first qubit, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts).",
    ("b", "Mat2"): "The gate for the second qubit, as `{ m => [...] }` with 8 numbers.",
    ("u", "Mat2"): "The gate, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts).",
    ("u", "Mat4"): "The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts).",
    ("y", "Mat4"): "The gate in the magic basis, as `{ m => [...] }` with 32 numbers.",
    ("m", "Mat4"): "The symmetric unitary matrix, as `{ m => [...] }` with 32 numbers.",
    ("c", "R3"): "The three Weyl coordinates.", ("phases", "R4"): "The four eigenvalue phases.",
    ("d", "dim"): "The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate).",
    ("u", "Slice"): "The matrix as a flat list of row-major real and imaginary parts.",
    ("v", "Slice"): "The second matrix, in the same form.",
}


def doc_for(n):
    s = secs[n]
    args, uses, setup, call, pr = F[n]
    sig = ", ".join("$" + a for a, _ in args)
    L = [f"### `{n}`", "", f"**In plain words:** {s['In plain words']}", ""]
    L += [f"- **Call:** `Math::RiceMath::Unitary::{n}({sig})`. The single precision call is `{n}_f32`.",
          "- **Inputs:**", "", "  | Name | Type | Unit | Meaning | Limits |", "  |---|---|---|---|---|"]
    for a, t in args:
        ty, un, lim = ARG[t]
        L.append(f"  | `{a}` | {ty} | {un} | {MEAN[(a, t)]} | {lim} |")
    L += ["", f"- **Result:** {s['Result']} In Perl, a matrix is a hash reference `{{ m => [...] }}`, "
          "and a list of numbers is an array reference.",
          f"- **Errors:** The call throws an error object (see `## Errors`) when {s['It fails when'].replace('It fails when', '').rstrip('.')}. "
          "Correct the input and call again.",
          "- **Example:** a short program and its printed result.", "", "```perl",
          "use Math::RiceMath::Unitary qw(%s);" % " ".join(dict.fromkeys(uses))]
    L += setup + [f"my $r = {call};", pr, "```", "", "```text", dump[n], "```", "",
                  f"- **Method:** {s['Method']}", ""]
    return "\n".join(L)


def anchor(n):
    return n.replace("_", "_")


lib = open("src/lib.rs", encoding="utf-8").read()
funcs = cp.crate_functions(lib)
missing = [f for f in funcs if cp.lookup({cp.norm(k): 1 for k in F}, f)[0] is False]
print("missing", missing, file=sys.stderr)

out = []
out.append("""# Math::RiceMath::Unitary, for Perl

""" + cp.LANGUAGES + """

`ricemath-unitary` is a library for quantum gates, the steps of a quantum program.
""" + " ".join(ft.split("## In plain words")[1].split("## Words to know")[0].split()).replace("Here is one example.", "\nHere is one example.", 1) + """

This page tells you how to use the library from Perl. The module is `Math::RiceMath::Unitary`.
It calls the C library of `ricemath-unitary` through `FFI::Platypus`.

## Install

Perl has no registry package yet. You build the library from a checkout of the repository.

- Supported: Perl 5.20 or newer, on Linux and macOS. The module `FFI::Platypus` 2.00 or newer must be installed.
- Build the C library: `cargo build --release -p ricemath-unitary-capi`. This makes `target/release/libricemath_unitary_capi.so` (`.dylib` on macOS).
- The module loads that file. To use another file, set the environment variable `RICEMATH_UNITARY_LIB` to its path.
- Point Perl at the module: `perl -Iperl/lib your_program.pl`. You can also run `cd perl && perl Makefile.PL && make test`.
- Import the functions that you need. All of them are optional exports:

```perl
use Math::RiceMath::Unitary qw(rx zyz_angles);
```

## Quick start

A program that gets a result. A matrix is a hash reference with the key `m`. It holds the row-major real and imaginary parts.

```perl
use Math::RiceMath::Unitary qw(rx zyz_angles);
my $angles = zyz_angles( rx(0.5) );
printf "%.6f %.6f %.6f %.6f\\n", @{$angles}{qw(theta phi lambda phase)};
```

```text
""" + dump["zyz_angles"] + """
```

A program that shows an error. A matrix with 8 zeros is not unitary, so the call throws an error object:

```perl
use Math::RiceMath::Unitary qw(zyz_angles);
my $result = eval { zyz_angles( { m => [ (0) x 8 ] } ) };
if ( !defined $result && ref $@ && $@->isa('Math::RiceMath::Unitary::Error') ) {
    print 'caught ', ref $@, ': ', $@->kind_name, q{ }, $@->field, "\\n";
}
```

```text
caught Math::RiceMath::Unitary::Error::InvalidInput: invalid_input u
```

## Functions

Each function has a section below. Each function also has a single precision twin with the suffix `_f32`.

| Function | Group |
|---|---|
""")
groups = {}
cur = None
for h, body in re.findall(r"^(##|###) (.*?)$", ft, re.M)[0:0]:
    pass
for line in ft.split("\n"):
    if line.startswith("## "):
        cur = line[3:]
    elif line.startswith("### "):
        groups[line[4:].strip("`")] = cur
for n in ORDER:
    out.append(f"| [`{n}`](#{n.replace('_', '_')}) | {groups.get(n, '')} |\n")
out.append("\n")
out.append("""More functions of the Perl module have no section yet: `xyx_angles`, `xzx_angles`, `yzy_angles`, `zsx_angles`, `psx_angles`, `rxx`, `ryy`, `rzz`, `cphase`, `fsim`, `controlled`, `entangling_power`, `entangling_power_from_weyl`, `locally_equivalent`, `operator_schmidt_from_weyl`, `operator_entanglement`, `operator_entanglement_from_weyl`, `canonical_overlap`, `canonical_process_fidelity`, `canonical_average_gate_infidelity`, `diamond_distance_from_phases`, `diamond_distance_one_qubit`, `three_cnot_angles`, `three_cnot_circuit`, `synthesize`, `mirror_weyl_coordinates`, `mirror_from_weyl`, `cnot_count`, `cnot_count_from_weyl` and `is_perfect_entangler`.
The `perldoc Math::RiceMath::Unitary` page lists the call and the result type of each one.

""")
for n in ORDER:
    out.append(doc_for(n) + "\n")
out.append("""## Errors

A function throws an object of the class `Math::RiceMath::Unitary::Error`. The object turns into its message when you print it.
The class of the object tells the kind of the error:

- `Math::RiceMath::Unitary::Error::InvalidInput`: an input is not valid (for example NaN, or a matrix that is not unitary).
- `Math::RiceMath::Unitary::Error::NoValue`: the input is valid, but the function has no answer for it (for example `kron_factor` of a gate that entangles).
- `Math::RiceMath::Unitary::Error::NullPointer`, `Panic` and `UnknownError`: a fault inside the library. Report it on the issues page.
- `Math::RiceMath::Unitary::Error::LibraryNotFound`: Perl could not find the C library. Build it, or set `RICEMATH_UNITARY_LIB`.

Each object has these methods: `status`, `kind` (a number), `kind_name` (a word such as `invalid_input`), `field` (the name of the input that is wrong), `reason` (the cause), and `position` (a number from 0, or `undef`).
The methods `expected`, `found`, `index`, `expected_value` and `found_value` give a number when the library sets it, and `undef` when it does not.
A wrong Perl shape (for example a matrix with the wrong count of numbers) throws before the library runs. A call with the wrong count of arguments does the same.

Catch an error with `eval`, as the second Quick start program shows. Test the class with `isa`.

## Number types

- Perl numbers are double precision floats. A function without suffix works in double precision.
- A function with the suffix `_f32` works in single precision (32 bits). It gives results with fewer correct digits.
- A matrix is a hash reference `{ m => [...] }`: 8 numbers for a 2 by 2 matrix and 32 numbers for a 4 by 4 matrix. Each complex number takes two places (real part, then imaginary part).
- A complex result is a hash reference with `re` and `im`. A list of numbers is an array reference.
- Angles are in radians.

## Accuracy

The tests compare each function with values from mpmath at 60 digits, in single and in double precision.
The tests cover 26 functions, with 369 test rows for each precision. Of these rows, 70 must give an error.
For 12 functions, numpy and scipy give a second set of values.
The largest allowed error for each function is 32 `eps * scale`. Here `eps` is the smallest step of the number type.
Two functions have a larger limit: `special_unitary` in double precision (64), and `average_gate_infidelity` (512 in single precision and 268435456 in double precision).
The Perl module gives the same bits as the C library for every test row.
See the [validation report](https://github.com/ricemath/ricemath-unitary/blob/main/docs/validation-report.json).

## Release notes

The newest release is first. This list holds only what a Perl user can see. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

- The Perl module is in the repository. No registry has it, so you build it from a checkout.
- It has the same version number as the Rust crate: 0.1.1.
- The Rust crate `ricemath-unitary` 0.1.1 (2026-12-08) and 0.1.0 (2026-12-08) are on crates.io. They give the same results as the Perl module.

## Help

If something is wrong or unclear, open a ticket on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

""" + cp.FOOTER + """

## Technical notes

These notes are for people who work on the binding.

- `perl/lib/Math/RiceMath/Unitary.pm` holds one table of functions. A loop makes the double and the `_f32` call of each row from it.
- `perl/lib/Math/RiceMath/Unitary/FFI.pm` loads the C library and defines the records of the C interface.
- `perl/lib/Math/RiceMath/Unitary/Error.pm` makes the error objects from the C error record.
- Each call makes its own result record and error record.
- The test `perl/t/10-replay.t` replays the results of the native test run. The test `perl/t/20-page.t` runs each example of this page and compares its output with the page. The Rust test `tests/perl_page.rs` replays the same examples with the library.
""")
open("docs/perl.md", "w", encoding="utf-8").write("".join(out))
