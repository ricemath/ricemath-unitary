//! Operator Schmidt oracle replay and independent entropy identities.
#[cfg(test)]
mod common;
use ricemath_unitary::local::{operator_entanglement, operator_entanglement_from_weyl, operator_schmidt_from_weyl};
use ricemath_unitary::{Complex, Error, Float};

fn properties<T: Float>() {
    let swap = core::array::from_fn(|i| core::array::from_fn(|j|
        Complex::real(T::from_usize(usize::from([0, 2, 1, 3][i] == j)))));
    assert!(common::close(operator_entanglement(&swap).unwrap(), T::from_f64(0.75), 64.0));
    let local = ricemath_unitary::kron(&ricemath_unitary::rx(T::from_f64(0.37)).unwrap(),
        &ricemath_unitary::ry(T::from_f64(-0.81)).unwrap()).unwrap();
    assert!(common::close(operator_entanglement(&local).unwrap(), T::ZERO, 64.0));
    for (c, want) in [([T::ZERO; 3], [1.0, 0.0, 0.0, 0.0]),
        ([T::FRAC_PI_4; 3], [0.5; 4])] {
        for (s, w) in operator_schmidt_from_weyl(c).unwrap().into_iter().zip(want) {
            assert!(common::close(s, T::from_f64(w), 32.0));
        }
    }
    for n in 0..32 {
        let c = [0.37, -0.21, 0.13].map(|v| T::from_f64(v * f64::from(n)));
        let [a, b, d] = c;
        let u = common::mul4(&local, &ricemath_unitary::canonical_gate(a, b, d).unwrap());
        let s = operator_schmidt_from_weyl(c).unwrap();
        assert!(s.windows(2).all(|p| p[0] >= p[1] && p[1] >= T::ZERO));
        assert!(common::close(s.into_iter().fold(T::ZERO, |a, s| a+s*s), T::ONE, 32.0));
        let e = operator_entanglement(&u).unwrap();
        assert!(common::close(e, operator_entanglement_from_weyl(c).unwrap(), 128.0));
        let es = operator_entanglement(&common::mul4(&u, &swap)).unwrap();
        let ep = T::from_f64(4.0/9.0)*(e+es-T::from_f64(0.75));
        assert!(common::close(ep, ricemath_unitary::invariants::entangling_power(&u).unwrap(), 256.0));
    }
}
#[test]
fn entropy_identities_both_precisions() { properties::<f64>(); properties::<f32>(); }
