//! Three-CNOT synthesis: oracle replay (O, X), errors, and rebuild properties (P).
#[cfg(test)]
mod common;
use ricemath_unitary::gates::{canonical_gate, kron, rx, ry, rz};
use ricemath_unitary::kak::{synthesize, three_cnot_angles, three_cnot_circuit};
use ricemath_unitary::{Complex, Error, Float, Mat4, phase_invariant_distance};

fn distance<T: Float>(u: &Mat4<T>, v: &Mat4<T>) -> f64 {
    phase_invariant_distance(4, &u.concat(), &v.concat())
        .unwrap()
        .to_f64()
}

fn replay<T: Float>(text: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 8);
        let a = common::args::<T>(r[2]);
        let result = match r[0] {
            "three_cnot_angles" => three_cnot_angles([a[0], a[1], a[2]]).map(Vec::from),
            "three_cnot_circuit" => {
                three_cnot_circuit([a[0], a[1], a[2]]).map(|u| common::flat4(&u))
            }
            "synthesize" => synthesize(&common::m4(&a)).map(|u| common::flat4(&u)),
            _ => panic!("unknown function: {line}"),
        };
        if r[3] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput {name,..})
                if r[3] == format!("InvalidInput:{name}")),
                "{line}"
            );
            errors += 1;
            continue;
        }
        let y = result.unwrap();
        let o = common::nums(r[4]);
        let x = common::nums(r[7]);
        assert_eq!(y.len(), o.len());
        assert_eq!(x.len(), o.len());
        let bound = common::num(r[5]) * common::num(r[6]) * common::eps::<T>();
        let cross = o
            .iter()
            .zip(&x)
            .map(|(v, w)| (v - w).abs())
            .fold(0.0, f64::max);
        for ((got, want), other) in y.iter().zip(&o).zip(&x) {
            assert!((got.to_f64() - want).abs() <= bound, "O {line}: {got:?}");
            assert!((got.to_f64() - other).abs() <= bound + cross, "X {line}");
        }
        if r[0] == "three_cnot_angles" {
            let circuit = three_cnot_circuit([y[0], y[1], y[2]]).unwrap();
            let can = canonical_gate(a[0], a[1], a[2]).unwrap();
            assert!(distance(&circuit, &can) <= 64.0 * common::eps::<T>());
        }
        values += 1;
    }
    assert_eq!((values, errors), (30, 28));
}

#[test]
fn oracle_rows_and_errors() {
    replay::<f64>(include_str!("data/synthesis.tsv"));
    replay::<f32>(include_str!("data/synthesis_f32.tsv"));
}

#[test]
fn named_gates_and_accepted_rounding() {
    for cols in [[0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3]] {
        let u: Mat4<f64> = core::array::from_fn(|i| {
            core::array::from_fn(|j| Complex::real(f64::from(u8::from(j == cols[i]))))
        });
        assert!(distance(&u, &synthesize(&u).unwrap()) < 256.0 * f64::EPSILON);
        let rounded = u.map(|r| r.map(|z| z.scale(1.0 + 1e-5)));
        assert!(distance(&u, &synthesize(&rounded).unwrap()) < 256.0 * f64::EPSILON);
    }
}

#[test]
fn random_operators_rebuild_and_f32_agrees() {
    for n in 0..48 {
        let t = f64::from(n) * 0.193;
        let c = [0.7 * t.sin(), 0.4 * (2.0 * t).cos(), 0.3 * (t + 0.8).sin()];
        let can = canonical_gate(c[0], c[1], c[2]).unwrap();
        let circuit = three_cnot_circuit(three_cnot_angles(c).unwrap()).unwrap();
        assert!(distance(&circuit, &can) < 64.0 * f64::EPSILON);
        let left = kron(&rx(t).unwrap(), &rz(t + 0.7).unwrap()).unwrap();
        let right = kron(&ry(0.3 - t).unwrap(), &rx(2.0 * t).unwrap()).unwrap();
        let u = common::mul4(&common::mul4(&left, &can), &right)
            .map(|r| r.map(|z| Complex::cis(t) * z));
        let v = synthesize(&u).unwrap();
        assert!(distance(&u, &v) < 1024.0 * f64::EPSILON);
        let u32 = u.map(|r| r.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im))));
        let v32 = synthesize(&u32).unwrap();
        assert!(distance(&u32, &v32) < 1024.0 * f64::from(f32::EPSILON));
        let promoted = v32.map(|r| r.map(|z| Complex::new(f64::from(z.re), f64::from(z.im))));
        assert!(distance(&v, &promoted) < 1024.0 * f64::from(f32::EPSILON));
    }
}
