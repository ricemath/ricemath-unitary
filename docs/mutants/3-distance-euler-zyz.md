Mutants not caught before this row: 36; killed by this row: 9; listed as equivalent: 11; remaining original mutations: 16 unresolved.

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

## Equivalence facts checked in the code

| Location | Mutation | Code fact giving equivalence |
|---|---|---|
| `src/chamber.rs:121`, `shift` | `>` to `>=` | At pi/4, subtracting pi/2 and then adding it in the following loop restores both the coordinate and the zero shift count exactly. |
| `src/distance.rs:177:29` | `<` to `<=` | The extra assignment only replaces a zero remainder with zero, and phase sorting and gap subtraction do not expose its sign. |
| `src/distance.rs:194` | `<` to `<=` | At arc pi, twice libm's sine of pi/2 is exactly two, the same value as the other branch. |
| `src/distance.rs:248` | `>` to `>=` | At zero discriminant magnitude, its argument is zero and the constructed square root has the same positive-zero components as Complex::zero. |
| `src/distance.rs:259` | `>` to `>=` | The selected root adds to h, so an accepted near-unitary matrix has a nonzero first eigenvalue and positive n1. |
| `src/distance.rs:262` | `-` to `+` | This fallback requires a zero first eigenvalue, which the root sign selection excludes for an accepted near-unitary matrix. |
| `src/euler_zyz.rs:172` | `>` to `>=` | A phase equal to pi is moved exactly to -pi and restored to pi by the following lower-endpoint check. |
| `src/euler_zyz.rs:248` | `>` to `>=` | A phase equal to pi is moved exactly to -pi and restored to pi by the following lower-endpoint loop. |
| `src/gates.rs:293` | `*` to `/` | All callers supply signs plus or minus one, which are their own reciprocals even for signed-zero multiplication and division. |
| `src/gates.rs:295` | `*` to `/` | The diagonal caller also supplies only signs plus or minus one, so division produces identical bits. |
| `src/weyl.rs:270` | `>` to `>=` | Moving the circular endpoint pi to -pi preserves the sorted circular gaps and the perfect-entangler classification. |

The three original local-pivot mutants remain subject to rejection-boundary verification:
exact products have their first eligible pivot in row zero, but this argument alone
is not a proof for every nearly product input accepted by the residual tolerance.

## Verified catches

| Location | Mutation | Regression and reason |
|---|---|---|
| `src/distance.rs:177:24` | `||` to `&&` | `coincident_phases_with_negative_roundoff_remainder` fails because disabling the negative-remainder guard gives nonzero distance for coincident phases. |
| `src/distance.rs:177:29` | `<` to `==` | The same regression fails because a negative remainder is no longer reset. |

| `src/euler_zyz.rs:172` | `>` to `==` | Verified by `u3_wraps_rebuild` and existing exact-angle endpoint tests. |
| `src/euler_zyz.rs:173` | `-` to `+` | Verified by U3 phases above pi reconstruction. |
| `src/euler_zyz.rs:173` | `-` to `/` | Verified by U3 phases above pi reconstruction. |

| `src/weyl.rs:271` | `-` to `+` | `entangler_within_chamber_rounding_band` fails when wrapping introduces a gap of more than pi. |
| `src/weyl.rs:272` | delete `-` | `entangler_within_chamber_rounding_band` fails when the wrong lower threshold shifts only part of the spectrum. |
| `src/chamber.rs:96` | `>` to `>=` | `chamber_large_cancelling_boundary_terminates` kills the stalled subprocess when pi cannot change the largest phase. |
| `src/chamber.rs:102` | `<` to `<=` | The same bounded subprocess test kills the negative-boundary stall when adding pi cannot change the smallest phase. |

These nine catches were executed by cargo-mutants 27.1.0 against the regression target.

## Original mutations still requiring a verdict

These entries are not claimed equivalent or killed until the replay completes.

| Location | Mutation | Remaining check |
|---|---|---|
| `src/distance.rs:254:18` | `*` to `+` | Check `diagonal_quarter_turn_channel` against the altered root sign decision. |
| `src/distance.rs:254:26` | `<` to `<=` | Check whether a zero real inner product can expose root-order rounding. |
| `src/distance.rs:254:26` | `<` to `==` | Check a nonzero real inner product at the rounding boundary. |
| `src/distance.rs:254:26` | `<` to `>` | Check a root-order rounding witness. |
| `src/distance.rs:255` | delete `-` | Check a root-order rounding witness. |
| `src/distance.rs:257` | `+` to `-` | Check a root-order rounding witness. |
| `src/distance.rs:259` | `>` to `<` | Check direct second-root subtraction against determinant recovery. |
| `src/distance.rs:259` | `>` to `==` | Check direct second-root subtraction against determinant recovery. |
| `src/distance.rs:260:40` | `/` to `*` | Check phase rounding after the altered positive normalization. |
| `src/euler_zyz.rs:246` | `+` to `-` | Check observable phase rounding after the final wrap. |
| `src/euler_zyz.rs:260` | `+` to `-` | Check observable phase rounding after the final wrap. |
| `src/local.rs:99:27` | `/` to `%` | Check nearly product inputs at the residual boundary, beyond exact-product row symmetry. |
| `src/local.rs:99:27` | `/` to `*` | Check nearly product inputs at the residual boundary, beyond exact-product row symmetry. |
| `src/local.rs:99:34` | `%` to `/` | Check nearly product inputs at the residual boundary, beyond exact-product row symmetry. |
| `src/weyl.rs:270` | `>` to `==` | Check wrapped negative-c2 spectra with `entangler_faces_and_adjacent_points`. |
| `src/weyl.rs:286` | `-` to `+` | Check the last circular-gap inequality against the face tests. |

## Additional survivors from the wider focused sweep

| Location | Mutation | Remaining check |
|---|---|---|
| `src/euler_zyz.rs:248:17` | `>` to `==` | The regression target does not rebuild general SX circuits, so check the existing `tests/euler_sx.rs` angle-range tests. |
| `src/euler_zyz.rs:260:25` | `+` to `*` | Check SX phase changes after wrapping on general inputs rather than treating this survivor as equivalent. |
| `src/weyl.rs:271:15` | `-` to `/` | Check accepted coordinates in the chamber tolerance band against the circular-gap classification. |

## Verification limits

The requested full six-file command was started and interrupted during its early
mutation builds; its 625-mutation sweep is incomplete. A focused cargo-mutants
27.1.0 run including all 36 original cases completed: 59 mutations, 19 caught,
34 missed, four unviable, two timeouts. The original-case count above excludes
extra mutations selected by the location filter. Every missed location from that
completed run appears in the tables above. The 16 unresolved originals are
survivors, not equivalents; this row remains incomplete until they are resolved.

The two focused-run timeouts were `sx_angles` at line 248 (`>` to `<`), whose
unbounded loop is described above, and the extra `is_perfect_entangler` line 272
(`<=` to `>`). The latter function contains no loop, so its five-second run
limit does not establish nontermination and needs a longer rerun.

Subsequent targeted runs verified two further Weyl catches using the rounding-band
test and two chamber catches using the bounded subprocess test. The latter test
kills and reaps a stalled child before failing, so mutations do not hang its parent.
The original ordinary-size boundary argument for `adjust` is insufficient:
subtracting or adding pi to a huge phase can round back to the unchanged value.

## Real-code issue reported without a source change

`src/chamber.rs:96-105`, `adjust`, can fail to terminate for finite phases
`[2^60, -2^60, tau, 0]`: the half-sum is pi, but subtracting pi from the
largest half-phase, `2^59`, rounds to that same value, so every iteration sees
the same sum. The negative counterpart stalls the second loop. This is a real
unbounded-input issue, separate from the two mutants tested at half-sum +/-pi/2.
Production code is unchanged, as required by the test-only scope.

Final validation: all stages through the XLL build and lint passed, but the gate
exited one at the Wine harness because Wine tried to create its server directory
under read-only `/run/user/1000`. Writable cache overrides fixed the earlier Go
cache failure; a temporary `XDG_RUNTIME_DIR` override did not relocate Wine's
server directory. `GATE GREEN` was not reached. All 15 regression-target tests
pass in 0.03 seconds, and final formatting, Clippy and whitespace checks passed.
