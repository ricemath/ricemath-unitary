Mutants not caught before this row: 36; killed by this row: verification pending; listed as equivalent: verification pending.

Locations use the original line numbers and function names from the work packet.
Production code is unchanged. Regression tests are in `tests/mutants_3_distance_euler_zyz.rs`.

## Timeout review (all 11 original mutations)

| Location | Mutation | Iteration limit that stops the loop? |
|---|---|---|
| `src/chamber.rs:73`, `sum4` | `+` to `-` | No: the finite fold feeds `adjust`, whose two while loops have no counter. |
| `src/chamber.rs:96`, `adjust` | `>` to `<` | No: the comparison can continue subtracting pi away from the target interval. |
| `src/chamber.rs:98`, `adjust` | `-` to `+` | No: adding pi can keep the positive sum above the limit. |
| `src/chamber.rs:102`, `adjust` | `<` to `>` | No: the comparison can continue adding pi away from the target interval. |
| `src/chamber.rs:104`, `adjust` | `+` to `*` | No: multiplication need not move the negative sum into the target interval. |
| `src/chamber.rs:104`, `adjust` | `+` to `-` | No: subtracting pi can keep the negative sum below the limit. |
| `src/euler_zyz.rs:248`, `sx_angles` | `>` to `<` | No: the reversed comparison can repeatedly subtract tau below the interval. |
| `src/euler_zyz.rs:249`, `sx_angles` | `-` to `+` | No: adding tau moves a positive phase away from the interval. |
| `src/euler_zyz.rs:251`, `sx_angles` | `<=` to `>` | No: the reversed comparison can repeatedly add tau above the interval. |
| `src/euler_zyz.rs:252`, `sx_angles` | `+` to `*` | No: multiplying a negative phase by tau moves it away from the interval. |
| `src/euler_zyz.rs:252`, `sx_angles` | `+` to `-` | No: subtracting tau moves a negative phase away from the interval. |

`chamber::adjust` and `euler_zyz::sx_angles` have no hard iteration bound;
these mutated loops can run indefinitely. No loop change is made in this test-only row.
