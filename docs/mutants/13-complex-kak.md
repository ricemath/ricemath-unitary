Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs `Complex::zero` | body `Self::real(T::ZERO)` to `Default::default()` | The default of the scalar types (f32, f64) is 0.0, so the value has the same bits as the real code. |
| src/kak.rs `factor`, `while phase > T::PI` | `>` to `>=` | For phase equal to PI, `>=` gives -PI, then the next loop (`<= -PI`) adds 2 PI and gives exactly PI again, so the result is the same. |
| src/symunitary.rs `joint`, `rdet4(&o) < T::ZERO` | `<` to `<=` | O is orthogonal, so its determinant is +1 or -1 and is never 0; the two comparisons agree. |

## Timeouts (src/kak.rs `factor`, phase normalisation)

Both `while` loops have no iteration limit; each stops only because the step moves phase toward the interval (-PI, PI].

| Mutation | Loop with a limit? |
|---|---|
| `phase - turn` to `phase + turn` in the first loop (line 125 of the listed commit) | No limit: for phase > PI the value grows and the loop does not end. |
| `phase + turn` to `phase - turn` in the second loop | No limit: for phase <= -PI the value falls and the loop does not end. |
| `<=` to `>` in the second loop condition | No limit when phase > -PI after the first loop (the usual case): phase - turn keeps the condition true. |
| `+` to `*` and `+` to `-` in the second loop body | No limit: the value does not move toward the interval. |

These loops are as designed for a finite phase (at most a few steps, since phase = g + two Kron phases). For a NaN phase both loops end at once. Code not changed in this row.
