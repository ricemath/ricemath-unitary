//! Regression tests for distance, Euler, chamber, and local-factor mutations.
#[cfg(test)]
mod common;

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::euler_zyz::{psx_angles, u3_angles, zsx_angles};
use ricemath_unitary::gates::{kron, u3};
use ricemath_unitary::local::kron_factor;
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{Complex, Float, Mat2, weyl_chamber};

/// Given antipodal eigenvalues, when compared, then the channels are perfectly distinguishable.
#[test]
fn antipodal_and_coincident_phases() {
    for phases in [[0.0, PI], [-PI, 0.0], [PI, PI], [0.0, 0.0]] {
        let expected: f64 = if phases[0].to_bits() == phases[1].to_bits() {
            0.0
        } else {
            2.0
        };
        assert_eq!(
            diamond_distance_from_phases(&phases).unwrap().to_bits(),
            expected.to_bits()
        );
    }
}

/// Given a chamber face, when reduced, then an already canonical point needs no moves.
#[test]
fn chamber_face_has_no_spurious_shift() {
    let r = weyl_chamber([FRAC_PI_2, FRAC_PI_2, -FRAC_PI_2, -FRAC_PI_2]).unwrap();
    assert_eq!(r.count, 0);
    assert_eq!(
        r.c.map(f64::to_bits),
        [FRAC_PI_4, 0.0, 0.0].map(f64::to_bits)
    );
}

/// Given a negative identity, when converted to U3, then its global phase stays at positive pi.
#[test]
fn u3_positive_pi_endpoint() {
    let z = Complex::zero();
    let n = Complex::real(-1.0_f64);
    let a = u3_angles(&[[n, z], [z, n]]).unwrap();
    assert_eq!(a.phase.to_bits(), PI.to_bits());
    assert!(a.theta.abs() <= f64::EPSILON);
}

/// Given phased U3 gates near angle wraps, when decomposed, then angles rebuild the input.
#[test]
fn u3_wraps_rebuild() {
    for phase in [-3.0, -FRAC_PI_2, 0.0, FRAC_PI_2, 3.0] {
        for phi in [-3.0, -FRAC_PI_2, FRAC_PI_2, 3.0] {
            for lambda in [-3.0, -FRAC_PI_2, FRAC_PI_2, 3.0] {
                let u = u3(FRAC_PI_2, phi, lambda)
                    .unwrap()
                    .map(|row| row.map(|z| Complex::cis(phase) * z));
                let e = u3_angles(&u).unwrap();
                assert!(e.phase > -PI && e.phase <= PI);
                let rebuilt = u3(e.theta, e.phi, e.lambda)
                    .unwrap()
                    .map(|row| row.map(|z| Complex::cis(e.phase) * z));
                for (x, y) in u.iter().flatten().zip(rebuilt.iter().flatten()) {
                    assert!((*x - *y).abs() <= 64.0 * f64::EPSILON);
                }
            }
        }
    }
}

/// Given identity, when decomposed with SX pulses, then the middle angle is positive pi.
#[test]
fn sx_zero_theta_and_phase_endpoints() {
    let o = Complex::one();
    let z = Complex::zero();
    let eye: Mat2<f64> = [[o, z], [z, o]];
    let a = zsx_angles(&eye).unwrap();
    assert_eq!(a[1].to_bits(), PI.to_bits());
    let b = psx_angles(&eye).unwrap();
    assert_eq!(b[1].to_bits(), PI.to_bits());
    // Multiplying identity by i moves the ZSX global phase to the closed endpoint.
    let phased = eye.map(|row| row.map(|v| Complex::new(-v.im, v.re)));
    let c = zsx_angles(&phased).unwrap();
    assert_eq!(c[3].to_bits(), PI.to_bits());
}

/// Given local products with off-diagonal pivots, when factored, then all entries rebuild.
#[test]
fn local_pivots_in_each_block_column() {
    for theta in [0.0, FRAC_PI_2, PI] {
        for other in [0.0, FRAC_PI_2, PI] {
            let a = u3(theta, FRAC_PI_2, -FRAC_PI_4).unwrap();
            let b = u3(other, -FRAC_PI_4, FRAC_PI_2).unwrap();
            let u = kron(&a, &b).unwrap();
            let f = kron_factor(&u).unwrap();
            let rebuilt = kron(&f.a, &f.b)
                .unwrap()
                .map(|row| row.map(|z| Complex::cis(f.phase) * z));
            assert!(common::max_diff4(&u, &rebuilt) <= 64.0 * f64::EPSILON);
        }
    }
}

/// Given Bell-producing and SWAP classes at the wrap, when classified, then only the former entangle.
#[test]
fn perfect_entangler_wrap_boundaries() {
    for (c, expected) in [
        ([FRAC_PI_4, FRAC_PI_4, 0.0], true),
        ([FRAC_PI_4, FRAC_PI_4, FRAC_PI_4], false),
        ([FRAC_PI_4, FRAC_PI_4, -FRAC_PI_4], false),
        ([FRAC_PI_4, 0.0, 0.0], true),
        ([FRAC_PI_4, FRAC_PI_4 / 2.0, -FRAC_PI_4 / 2.0], true),
    ] {
        assert_eq!(is_perfect_entangler(c), Ok(expected));
    }
}

/// Given a phase-rotated Pauli, when compared to identity, then its distance is exactly two.
fn pauli_distance<T: Float>() {
    let z = Complex::<T>::zero();
    let o = Complex::<T>::one();
    let eye = [[o, z], [z, o]];
    for phase in [0.0, 0.5, 2.0, -2.0] {
        let w = Complex::cis(T::from_f64(phase));
        let pauli = [[z, w], [w, z]];
        assert!(common::close(
            diamond_distance_one_qubit(&eye, &pauli).unwrap(),
            T::TWO,
            4.0
        ));
    }
}

#[test]
fn complex_root_channels_both_precisions() {
    pauli_distance::<f64>();
    pauli_distance::<f32>();
}

/// Given half-sums exactly at either adjust limit, when reduced, then the phases are rejected.
#[test]
fn chamber_adjust_half_turn_limits_are_invalid() {
    for sign in [-1.0, 1.0] {
        assert!(matches!(
            weyl_chamber([sign * PI, 0.0, 0.0, 0.0]),
            Err(ricemath_unitary::Error::InvalidInput { name: "phases", .. })
        ));
    }
}

/// Given exact diagonal quarter turns, when compared, then the distance has the sqrt(2) value.
#[test]
fn diagonal_quarter_turn_channel() {
    let z = Complex::zero();
    let o = Complex::one();
    let eye = [[o, z], [z, o]];
    for sign in [-1.0_f64, 1.0] {
        let v = [[o, z], [z, Complex::new(0.0, sign)]];
        let distance = diamond_distance_one_qubit(&eye, &v).unwrap();
        assert!((distance - core::f64::consts::SQRT_2).abs() <= 2.0 * f64::EPSILON);
    }
}

/// Given both sides of each entangler face, when classified, then the face inequalities hold.
#[test]
fn entangler_faces_and_adjacent_points() {
    let delta = 128.0 * f64::EPSILON;
    for c2 in [-FRAC_PI_4 / 8.0, 0.0, FRAC_PI_4 / 8.0] {
        for offset in [-delta, 0.0, delta] {
            let c = [FRAC_PI_4 * 0.75, FRAC_PI_4 * 0.25 + offset, c2];
            assert_eq!(is_perfect_entangler(c), Ok(offset >= 0.0));
            let c = [
                FRAC_PI_4 * 0.875,
                FRAC_PI_4 * 0.625 + offset,
                FRAC_PI_4 * 0.375,
            ];
            assert_eq!(is_perfect_entangler(c), Ok(offset <= 0.0));
        }
    }
}

/// Given coincident huge finite phases, when reduced, then the channel distance stays zero.
#[test]
fn coincident_phases_with_negative_roundoff_remainder() {
    // An exact binary input whose rounded quotient leaves a negative remainder.
    let phase = -f64::from_bits((1383_u64 << 52) | 0x000e_55fd_642b_fa42);
    assert_eq!(
        diamond_distance_from_phases(&[phase, phase])
            .unwrap()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

/// Given an accepted point just above the chamber face, when classified, then it still entangles.
#[test]
fn entangler_within_chamber_rounding_band() {
    // The spectrum has two pairs near antipodal points, with no gap above pi.
    let offset = 1024.0 * f64::EPSILON;
    assert_eq!(
        is_perfect_entangler([FRAC_PI_4 + offset, FRAC_PI_4, 0.0]),
        Ok(true)
    );
}

/// Given huge cancelling phases at an adjust boundary, when checked, then rejection terminates.
#[test]
fn chamber_large_cancelling_boundary_terminates() {
    const MARKER: &str = "RICEMATH_CHAMBER_BOUNDARY_CHILD";
    if let Ok(sign) = std::env::var(MARKER) {
        let huge = 2.0_f64.powi(60);
        let sign: f64 = sign.parse().unwrap();
        assert!(matches!(
            weyl_chamber([huge, -huge, sign * PI, 0.0]),
            Err(ricemath_unitary::Error::InvalidInput { name: "phases", .. })
        ));
        return;
    }
    for sign in ["1", "-1"] {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "chamber_large_cancelling_boundary_terminates"])
            .env(MARKER, sign)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        let success = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status.success();
            }
            if start.elapsed() >= core::time::Duration::from_millis(500) {
                child.kill().unwrap();
                child.wait().unwrap();
                break false;
            }
            std::thread::sleep(core::time::Duration::from_millis(1));
        };
        assert!(
            success,
            "adjust did not reject the {sign} boundary promptly"
        );
    }
}
