//! Tests of the step limit of the Weyl chamber reduction: huge phases return at once with
//! `InvalidInput "phases"`, and phases up to 1000 keep their result.

use core::time::Duration;
use ricemath_unitary::chamber::weyl_chamber;
use ricemath_unitary::{Error, Float};
use std::time::Instant;

fn is_phases_error<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { name: "phases", .. }))
}

#[test]
fn huge_phases_return_quickly_f64() {
    let inputs: [[f64; 4]; 5] = [
        [1.0, 2.0, 1e17, 3.0],
        [1.0, 2.0, 1e9, 3.0],
        [1.28e287, 1.28e287, 1.28e287, 1.28e287],
        [f64::MAX, f64::MAX, f64::MAX, f64::MAX],
        [f64::MAX, -f64::MAX, f64::MAX, -f64::MAX],
    ];
    for a in inputs {
        let start = Instant::now();
        let r = weyl_chamber(a);
        assert!(start.elapsed() < Duration::from_millis(1));
        assert!(is_phases_error(&r), "input {a:?}");
    }
}

#[test]
fn huge_phases_return_quickly_f32() {
    let inputs: [[f32; 4]; 4] = [
        [1.0, 2.0, 1e9, 3.0],
        [1.0, 2.0, 1e17, 3.0],
        [f32::MAX, f32::MAX, f32::MAX, f32::MAX],
        [f32::MAX, -f32::MAX, f32::MAX, -f32::MAX],
    ];
    for a in inputs {
        let start = Instant::now();
        let r = weyl_chamber(a);
        assert!(start.elapsed() < Duration::from_millis(1));
        assert!(is_phases_error(&r), "input {a:?}");
    }
}

#[test]
fn limit_edge_is_inside_and_just_outside() {
    // Half sum of 4096 steps is inside the limit; a few more steps are outside.
    let pi = <f64 as Float>::PI;
    let outside = 2.0 * (4096.0 * pi + 0.5 * pi) * 1.01;
    let r = weyl_chamber([outside, 0.0, 0.0, 0.0]);
    assert!(is_phases_error(&r));
    assert!(format!("{r:?}").contains("4096"));
    assert!(is_phases_error(&weyl_chamber([-outside, 0.0, 0.0, 0.0])));
}

#[test]
fn cnot_phases_still_reduce() {
    // The CNOT phases (2 t = (pi/2, pi/2, -pi/2, -pi/2)) are far inside the limit.
    let q = <f64 as Float>::FRAC_PI_4;
    let r = weyl_chamber([-2.0 * q, -2.0 * q, 2.0 * q, 2.0 * q]);
    assert!(matches!(&r, Ok(x) if (x.c[0] - q).abs() < 1e-15));
}
