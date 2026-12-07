Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1 (cargo-mutants was not run in this session; the entry was checked by hand).

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs line 59, `Complex::zero` | `Self::real(T::ZERO)` to `Default::default()` | `Float` is sealed to `f32` and `f64` (`src/float.rs`, `private::Sealed`), whose `Default` value is `+0.0`, the same bits as `ZERO = 0.0`, and `Complex` derives `Default` field by field, so both give `re = +0.0, im = +0.0`. |

`tests/mutants_5_complex.rs` pins the bits of `Complex::zero()` (positive zero in both parts, for `f32` and `f64`), so a later change of `Float::ZERO` or of the `Default` derive that breaks the equivalence is seen.
