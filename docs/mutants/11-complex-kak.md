Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs `Complex::zero` | `Self::real(T::ZERO)` to `Default::default()` | `Complex` derives `Default` and its fields default to `0` of the scalar type, which is `T::ZERO`, so both give the same value. |
| src/kak.rs `kak_decompose`, `while phase > T::PI` | `>` to `>=` | A phase of exactly pi would become -pi, but the next loop `while phase <= -T::PI` adds 2 pi and returns it to pi; the result is the same (`tests/mutants_11_complex_kak.rs` checks that -I gives pi). |
| src/symunitary.rs `symmetric_unitary_eigen`, `rdet4(&o) < T::ZERO` | `<` to `<=` | `o` is an orthogonal matrix, so its determinant is near +1 or -1 and never 0; the two comparisons agree. |

## TIMEOUT mutants (src/kak.rs, phase reduction loops)

The two `while` loops in `kak_decompose` have no iteration limit. They end only because each step moves `phase` toward `(-pi, pi]`.

- Line 125 (`turn = PI + PI`, `+` to `-`): `turn` is 0, so `phase` never changes; the loop does not end if the phase is out of range. No limit.
- Line 127 (`phase - turn`, `-` to `+`): `phase` moves away from the range; no limit.
- Line 129 (`<=` to `>`): the loop runs while `phase > -pi`, and adds `turn`; no limit.
- Line 130 (`phase + turn`, `+` to `*` or `-`): `phase` is not moved by 2 pi toward the range; no limit.

These are unbounded loops under a changed line. The real code is not changed in this row.
