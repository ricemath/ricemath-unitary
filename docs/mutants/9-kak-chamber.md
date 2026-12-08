Not caught before this row: 5. Killed by this row: 1. Listed as equivalent: 4.

# Mutants of `src/kak.rs`, `src/chamber.rs`, `src/complex.rs`, `src/symunitary.rs`

Source: cargo-mutants 27.1.0.

## Killed

`src/kak.rs:124:23` (`factor`, `g + left.phase` to `g - left.phase`):
`tests/mutants_9_kak_chamber.rs`. `left.phase` is 0 or `pi` only up to rounding, so the sign
changes the last bits of the phase. `7-kak-chamber.md` lists this mutant as equivalent; that
holds only up to rounding, not bit for bit.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/chamber.rs:121:13` (`shift`) | `>` to `>=` | Only `x == FRAC_PI_4` differs, and then `x - FRAC_PI_2 == -FRAC_PI_4` is exact and the second loop adds `FRAC_PI_2` back exactly, so `x` is the same and `k` has the same net value. |
| `src/complex.rs:59:9` (`Complex::zero`) | body to `Default::default()` | `Complex` derives `Default`, `Float` is sealed to `f32` and `f64`, and their default is `+0.0`, the same bits as `T::ZERO`. |
| `src/kak.rs:126:17` (`factor`) | `>` to `>=` | Only `phase == PI` differs, and then `PI - (PI + PI) == -PI` exactly, which the `<= -PI` loop turns back into `PI` exactly. |
| `src/symunitary.rs:186:18` (`joint`) | `<` to `<=` | `o` starts as the identity and changes only by at most `MAX_SWEEPS` sweeps of plane rotations and by column swaps, so `rdet4(&o)` is near `+1` or `-1` and never 0. |

## Mutants with a test run over 120 seconds

None of these loops has an iteration limit: each is a `while` on a float compare with no
counter. So each changed line can make its loop run with no end. The code is not changed here.

| Location | Mutation | Iteration limit? | Why the loop does not stop |
|---|---|---|---|
| `src/chamber.rs:73:38` (`sum4`) | `+` to `-` | no | The sum changes sign, so each step of `adjust` moves it away from its bound. |
| `src/chamber.rs:96:13` (`adjust`) | `>` to `<` | no | Each pass lowers a sum that is already below `pi/2`. |
| `src/chamber.rs:98:28` (`adjust`) | `-` to `+` | no | Each pass raises a sum that is above `pi/2`. |
| `src/chamber.rs:102:13` (`adjust`) | `<` to `>` | no | Each pass raises a sum that is already above `-pi/2`. |
| `src/chamber.rs:104:28` (`adjust`) | `+` to `*` | no | The smallest entry is negative and times `pi` goes further down. |
| `src/chamber.rs:104:28` (`adjust`) | `+` to `-` | no | Each pass lowers a sum that is below `-pi/2`. |
| `src/kak.rs:125:22` (`factor`) | `+` to `-` | no | `turn` is 0, so a phase outside the range never changes. |
| `src/kak.rs:127:23` (`factor`) | `-` to `+` | no | A phase above `pi` grows each pass. |
| `src/kak.rs:129:17` (`factor`) | `<=` to `>` | no | Each pass raises a phase that is already above `-pi`. |
| `src/kak.rs:130:23` (`factor`) | `+` to `*` | no | A phase `<= -pi` times `2 pi` goes further down. |
| `src/kak.rs:130:23` (`factor`) | `+` to `-` | no | A phase `<= -pi` falls each pass. |
