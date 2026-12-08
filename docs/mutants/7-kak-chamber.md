Not caught before this row: 5. Killed by this row: 0. Listed as equivalent: 5.

# Mutants of `src/kak.rs`, `src/chamber.rs`, `src/complex.rs`, `src/symunitary.rs`

Source: cargo-mutants 27.1.0 at commit b31d93f9d3. The tests in `tests/mutants_7_kak_chamber.rs`
pin the observable result at each boundary below; they pass with the real code and with each
equivalent mutant.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/chamber.rs:121:13` (`shift`) | `>` to `>=` | Only `x == FRAC_PI_4` differs, and then `x - FRAC_PI_2 == -FRAC_PI_4` and `-FRAC_PI_4 + FRAC_PI_2 == FRAC_PI_4` are exact (Sterbenz), so the second loop restores `x` with `k == 0` and no `Shift` is pushed. |
| `src/complex.rs:59:9` (`Complex::zero`) | body to `Default::default()` | `Complex` derives `Default` (`src/complex.rs:11`) and the `Default` of `f32`/`f64` is `+0.0`, the same bits as `T::ZERO`. |
| `src/kak.rs:124:23` (`factor`) | `g + left.phase` to `g - left.phase` | `K1 L1` is in `SU(2) x SU(2)` (from_magic of a real orthogonal matrix of determinant 1, times `kron(v, v)` and `kron(i P, I)` with `v, i P` in `SU(2)`), so `kron_factor` gives `left.phase` 0 or `pi`, and `+ pi` and `- pi` differ by `2 pi`, which the wrap loops remove. |
| `src/kak.rs:126:17` (`factor`) | `>` to `>=` | Only `phase == PI` differs, and then `PI - (PI + PI) == -PI` exactly, which the `<= -PI` loop turns back into `PI` exactly. |
| `src/symunitary.rs:186:18` (`symmetric_unitary_eigen`) | `<` to `<=` | `o` starts as the identity and changes only by Jacobi plane rotations and column swaps, so `rdet4(&o)` is near `+1` or `-1` and is never exactly 0 (NaN fails both comparisons). |

## Mutants with a test run over 120 seconds

None of these loops has an iteration limit: each is a `while` on a float compare with no
counter. Each mutant below can make its loop run with no end; the real code ends because each
pass moves the value toward the bound by a fixed nonzero step. The code is not changed in this
row (tests only).

| Location | Mutation | Iteration limit? | Why the loop does not stop |
|---|---|---|---|
| `src/chamber.rs:73:38` (`sum4`) | `+` to `-` | no | `s` becomes `-(t0 + t1 + t2 + t3)`, so lowering the largest `t_k` by `pi` in `adjust` raises `s`, and `while s > pi/2` never ends. |
| `src/chamber.rs:96:13` (`adjust`) | `>` to `<` | no | For `s < pi/2` each pass lowers `s` by `pi`, so `s` stays below `pi/2` for ever. |
| `src/chamber.rs:98:28` (`adjust`) | `-` to `+` | no | The largest `t_k` gets `+ pi`, so `s` grows and stays above `pi/2`. |
| `src/chamber.rs:102:13` (`adjust`) | `<` to `>` | no | For `s > -pi/2` each pass raises `s` by `pi`, so `s` stays above `-pi/2`. |
| `src/chamber.rs:104:28` (`adjust`) | `+` to `*` | no | The smallest `t_k` (negative) times `pi` goes further down, so `s` stays below `-pi/2`. |
| `src/chamber.rs:104:28` (`adjust`) | `+` to `-` | no | The smallest `t_k` gets `- pi`, so `s` falls and stays below `-pi/2`. |
| `src/kak.rs:125:22` (`factor`) | `+` to `-` | no | `turn` is `0`, so `while phase > PI` subtracts 0 and never ends when the phase sum is above `pi`. |
| `src/kak.rs:127:23` (`factor`) | `-` to `+` | no | The phase grows by `2 pi` each pass and stays above `pi`. |
| `src/kak.rs:129:17` (`factor`) | `<=` to `>` | no | Each pass adds `2 pi` to a phase above `-pi`, so it stays above `-pi`. |
| `src/kak.rs:130:23` (`factor`) | `+` to `*` | no | A phase `<= -pi` times `2 pi` goes further down (or stays at `-inf`) and stays `<= -pi`. |
| `src/kak.rs:130:23` (`factor`) | `+` to `-` | no | The phase falls by `2 pi` each pass and stays `<= -pi`. |
