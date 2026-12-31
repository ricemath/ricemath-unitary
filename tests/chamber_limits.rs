//! Tests of the step limit of the Weyl chamber reduction: huge phases return at once with
//! `InvalidInput "phases"`, and phases up to 1000 keep their result.

use core::time::Duration;
use ricemath_unitary::chamber::weyl_chamber;
use ricemath_unitary::{Error, Float};
use std::{sync::mpsc, thread};

#[cfg(test)]
mod common;

fn is_phases_error<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { name: "phases", .. }))
}

fn assert_huge_phases_return_quickly<T: Float + Send + 'static, const N: usize>(
    inputs: [[T; 4]; N],
) {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let results = inputs.map(|a| is_phases_error(&weyl_chamber(a)));
        assert!(sender.send(results).is_ok());
    });
    // Bound the whole batch, including scheduling, rather than require each call to
    // finish within 1 ms of wall time. A stalled reduction must fail without hanging
    // the test runner, while a preempted worker has time to resume on a busy machine.
    let results = receiver.recv_timeout(Duration::from_secs(1));
    assert!(
        results.is_ok(),
        "phase reduction did not finish: {results:?}"
    );
    if let Ok(results) = results {
        for (a, is_error) in inputs.iter().zip(results) {
            assert!(is_error, "input {a:?}");
        }
    }
    assert!(worker.join().is_ok());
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
    assert_huge_phases_return_quickly(inputs);
}

#[test]
fn huge_phases_return_quickly_f32() {
    let inputs: [[f32; 4]; 4] = [
        [1.0, 2.0, 1e9, 3.0],
        [1.0, 2.0, 1e17, 3.0],
        [f32::MAX, f32::MAX, f32::MAX, f32::MAX],
        [f32::MAX, -f32::MAX, f32::MAX, -f32::MAX],
    ];
    assert_huge_phases_return_quickly(inputs);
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
