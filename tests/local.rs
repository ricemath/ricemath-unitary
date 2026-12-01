//! Replay and route P tests for the factors of product operators.
#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, kron, rz, u3};
use ricemath_unitary::local::kron_factor;
use ricemath_unitary::{Complex, Error, Float, Mat2, Mat4};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("kron_factor", |_, _, a| {
        kron_factor(&common::m4(a)).map(|f| {
            vec![
                f.a[0][0].abs(),
                f.a[0][1].abs(),
                f.b[0][0].abs(),
                f.b[0][1].abs(),
            ]
        })
    });
    assert_eq!((r.rows, r.error_rows), (13, 4));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn products<T: Float>() -> [Mat4<T>; 5] {
    core::array::from_fn(|i| {
        let t = T::from_usize(i);
        // The first factor is diagonal in case zero, so its off-diagonal entries vanish.
        let a = if i == 0 {
            rz(T::from_f64(0.7)).unwrap()
        } else {
            u3(t * T::from_f64(0.6), -t, T::from_f64(0.3)).unwrap()
        };
        let b = u3(T::from_f64(1.1), t * T::from_f64(0.4), -t).unwrap();
        let w = Complex::cis(t - T::from_f64(2.1));
        kron(&a, &b).unwrap().map(|row| row.map(|z| w * z))
    })
}

fn determinant<T: Float>(m: &Mat2<T>) -> Complex<T> {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// Given five phased products, when factored, then they rebuild and both determinants are one.
fn rebuild<T: Float>() {
    let bound = T::from_f64(64.0) * T::EPSILON;
    for u in products::<T>() {
        let f = kron_factor(&u).unwrap();
        let w = Complex::cis(f.phase);
        let rebuilt = kron(&f.a, &f.b).unwrap().map(|row| row.map(|z| w * z));
        assert!(common::max_diff4(&u, &rebuilt) <= bound.to_f64());
        assert!((determinant(&f.a) - Complex::one()).abs() <= bound);
        assert!((determinant(&f.b) - Complex::one()).abs() <= bound);
        assert!(common::defect4(&kron(&f.a, &f.b).unwrap()) <= bound.to_f64());
    }
}

#[test]
fn products_rebuild_f64() {
    rebuild::<f64>();
}

#[test]
fn products_rebuild_f32() {
    rebuild::<f32>();
}

/// Given non-products, including singular pivot blocks, when factored, then no value exists.
fn non_products<T: Float>() {
    let z = Complex::<T>::zero();
    let o = Complex::<T>::one();
    let cnot = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    let swap = [[o, z, z, z], [z, z, o, z], [z, o, z, z], [z, z, z, o]];
    let entangler = canonical_gate(T::from_f64(0.3), T::from_f64(0.2), T::from_f64(0.1)).unwrap();
    for u in [cnot, swap, entangler] {
        assert!(matches!(kron_factor(&u), Err(Error::NoValue { .. })));
    }
}

#[test]
fn non_products_f64() {
    non_products::<f64>();
}

#[test]
fn non_products_f32() {
    non_products::<f32>();
}

/// Given invalid entries or a nonunitary scale, when checked, then the error names u.
fn invalid_inputs<T: Float>() {
    let u = products::<T>()[0];
    let mut nan = u;
    nan[0][0].re = T::from_f64(f64::NAN);
    let scaled = u.map(|row| row.map(|z| z.scale(T::from_f64(1.01))));
    for bad in [nan, scaled] {
        assert!(matches!(
            kron_factor(&bad),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
}

#[test]
fn invalid_inputs_f64() {
    invalid_inputs::<f64>();
}

#[test]
fn invalid_inputs_f32() {
    invalid_inputs::<f32>();
}

/// Given the same products rounded to f32, when factored, then magnitudes agree with f64.
#[test]
fn precisions_agree() {
    for u in products::<f64>() {
        let rounded =
            u.map(|row| row.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im))));
        let wide = kron_factor(&u).unwrap();
        let narrow = kron_factor(&rounded).unwrap();
        for (a, b) in [(wide.a, narrow.a), (wide.b, narrow.b)] {
            for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
                assert!((x.abs() - f64::from(y.abs())).abs() <= 256.0 * f64::from(f32::EPSILON));
            }
        }
    }
}
