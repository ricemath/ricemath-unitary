//! Operator Schmidt oracle replay and independent entropy identities.
#[cfg(test)]
mod common;
use ricemath_unitary::local::{
    operator_entanglement, operator_entanglement_from_weyl, operator_schmidt_from_weyl,
};
use ricemath_unitary::{Complex, Error, Float};

fn properties<T: Float>() {
    let swap = core::array::from_fn(|i| {
        core::array::from_fn(|j| Complex::real(T::from_usize(usize::from([0, 2, 1, 3][i] == j))))
    });
    assert!(common::close(
        operator_entanglement(&swap).unwrap(),
        T::from_f64(0.75),
        64.0
    ));
    let local = ricemath_unitary::kron(
        &ricemath_unitary::rx(T::from_f64(0.37)).unwrap(),
        &ricemath_unitary::ry(T::from_f64(-0.81)).unwrap(),
    )
    .unwrap();
    assert!(common::close(
        operator_entanglement(&local).unwrap(),
        T::ZERO,
        64.0
    ));
    for (c, want) in [
        ([T::ZERO; 3], [1.0, 0.0, 0.0, 0.0]),
        ([T::FRAC_PI_4; 3], [0.5; 4]),
    ] {
        for (s, w) in operator_schmidt_from_weyl(c).unwrap().into_iter().zip(want) {
            assert!(common::close(s, T::from_f64(w), 32.0));
        }
    }
    let mut seed = 1907_u32;
    for _ in 0..32 {
        let c = [T::ZERO; 3].map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            T::from_f64(4.0 * f64::from(seed) / f64::from(u32::MAX) - 2.0)
        });
        let [a, b, d] = c;
        let u = common::mul4(&local, &ricemath_unitary::canonical_gate(a, b, d).unwrap());
        let s = operator_schmidt_from_weyl(c).unwrap();
        assert!(s.windows(2).all(|p| p[0] >= p[1] && p[1] >= T::ZERO));
        assert!(common::close(
            s.into_iter().fold(T::ZERO, |a, s| a + s * s),
            T::ONE,
            32.0
        ));
        let e = operator_entanglement(&u).unwrap();
        assert!(common::close(
            e,
            operator_entanglement_from_weyl(c).unwrap(),
            128.0
        ));
        let es = operator_entanglement(&common::mul4(&u, &swap)).unwrap();
        let ep = T::from_f64(4.0 / 9.0) * (e + es - T::from_f64(0.75));
        assert!(common::close(
            ep,
            ricemath_unitary::invariants::entangling_power(&u).unwrap(),
            256.0
        ));
    }
}
#[test]
fn entropy_identities_both_precisions() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(r[2]);
        let result = match r[0] {
            "operator_schmidt_from_weyl" => {
                operator_schmidt_from_weyl([a[0], a[1], a[2]]).map(Vec::from)
            }
            "operator_entanglement_from_weyl" => {
                operator_entanglement_from_weyl([a[0], a[1], a[2]]).map(|v| vec![v])
            }
            "operator_entanglement" => operator_entanglement(&common::m4(&a)).map(|v| vec![v]),
            _ => panic!("unknown function"),
        };
        if r[3] == "-" {
            let o = common::nums(r[4]);
            let x = common::nums(r[7]);
            let y = result.unwrap();
            assert_eq!(y.len(), o.len());
            let bound = common::num(r[5]) * common::num(r[6]) * common::eps::<T>();
            for ((v, o), x) in y.into_iter().zip(o).zip(x) {
                let v = v.to_f64();
                assert!(common::within((v - o).abs(), bound), "{line}: {v}");
                assert!(common::within((v - x).abs(), bound + (o - x).abs()));
            }
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput {name,..}) if r[3] == format!("InvalidInput:{name}"))
            );
        }
        count += 1;
    }
    assert_eq!(count, 25);
}
#[test]
fn oracle_rows_and_input_errors() {
    replay::<f64>(include_str!("data/operator_schmidt.tsv"));
    replay::<f32>(include_str!("data/operator_schmidt_f32.tsv"));
}
