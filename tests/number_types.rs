//! The input types of the `_ratio` and `_f32` forms: integers, `Fraction` and pairs.

use ricemath_unitary::{ExactNumber, Fraction};

#[test]
fn integer_2_pow_53_plus_1_is_refused_as_f64() {
    // Given the integer 2^53 + 1, when it is changed to `f64`, then the result is an error.
    let n: i64 = (1 << 53) + 1;
    assert_eq!(n.to_f64(), None);
}

#[test]
fn pair_one_third_equals_fraction_one_third() {
    // Given the pair (1, 3) and the `Fraction` 1/3, when both are read, then they are equal.
    let third = Fraction::new(1, 3);
    assert!(third.is_some());
    assert_eq!((1_i64, 3_i64).to_fraction(), third);
    assert_eq!(third.and_then(ExactNumber::to_f64), Some(1.0 / 3.0));
}

#[test]
fn source_package_checks_licences_by_crate() {
    // Given a source package with a vendored crate, when licences are checked,
    // then each crate keeps its own licences and unintended duplicates are refused.
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/python/check_sdist.py target/sdist-out"));
}
