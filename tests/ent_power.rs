//! Entangling power oracle replay and local equivalence properties.
#[cfg(test)]
mod common;
use ricemath_unitary::invariants::{
    entangling_power, entangling_power_from_weyl, locally_equivalent,
};
use ricemath_unitary::{Complex, Error, Float};

fn replay_and_properties<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(r[2]);
        let result = match r[0] {
            "entangling_power_from_weyl" => entangling_power_from_weyl([a[0], a[1], a[2]]),
            "entangling_power" => entangling_power(&common::m4(&a)),
            "locally_equivalent" => {
                locally_equivalent(&common::m4(&a), &common::m4(&a[32..]), a[64])
                    .map(|b| if b { T::ONE } else { T::ZERO })
            }
            _ => panic!("unknown function"),
        };
        if r[3] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput {name,..}) if r[3] == format!("InvalidInput:{name}"))
            );
            continue;
        }
        let y = result.unwrap().to_f64();
        let o: f64 = common::num(r[4]);
        let bound = common::num(r[5]) * common::num(r[6]) * common::eps::<T>();
        if r[0] == "locally_equivalent" {
            assert_eq!(y.to_bits(), o.to_bits());
            assert_eq!(y.to_bits(), common::num(r[7]).to_bits());
        } else {
            assert!((y - o).abs() <= bound, "{line}: {y}");
            let x: f64 = common::num(r[7]);
            assert!((y - x).abs() <= bound + (o - x).abs());
        }
        count += 1;
    }
    assert!(count > 100);

    // Exercise the independent gate identities for each replayed precision.
    let perm = |cols: [usize; 4]| {
        core::array::from_fn(|i| {
            core::array::from_fn(|j| Complex::real(T::from_usize(usize::from(cols[i] == j))))
        })
    };
    let identity = perm([0, 1, 2, 3]);
    let cnot = perm([0, 1, 3, 2]);
    let swap = perm([0, 2, 1, 3]);
    let mut cz = identity;
    cz[3][3] = -Complex::<T>::one();
    for (u, want) in [(identity, 0.0), (cnot, 2.0 / 9.0), (swap, 0.0)] {
        assert!(common::close(
            entangling_power(&u).unwrap(),
            T::from_f64(want),
            64.0
        ));
    }
    assert!(locally_equivalent(&cnot, &cz, T::from_f64(1e-5)).unwrap());
    assert!(!locally_equivalent(&cnot, &swap, T::from_f64(1e-5)).unwrap());
    for c in [[0.0; 3], [0.6, 0.3, -0.2], [1e-7, 0.0, 0.0]] {
        let [a, b, d] = c.map(T::from_f64);
        let u = ricemath_unitary::gates::canonical_gate(a, b, d).unwrap();
        let c = ricemath_unitary::weyl_coordinates(&u).unwrap();
        assert!(
            (entangling_power(&u).unwrap() - entangling_power_from_weyl(c).unwrap()).abs()
                <= T::from_usize(256) * T::EPSILON
        );
    }
}
#[test]
fn oracle_rows_properties_and_tolerance_boundaries() {
    replay_and_properties::<f64>(include_str!("data/ent_power.tsv"));
    replay_and_properties::<f32>(include_str!("data/ent_power_f32.tsv"));

    for a in [1e-7, 1e-9, 1e-12] {
        let leading = (8.0 / 9.0) * a * a;
        for (got, eps) in [
            (
                entangling_power_from_weyl([a, 0.0, 0.0]).unwrap(),
                f64::EPSILON,
            ),
            (
                f64::from(entangling_power_from_weyl([f32::from_f64(a), 0.0, 0.0]).unwrap()),
                f64::from(f32::EPSILON),
            ),
        ] {
            assert!((got / leading - 1.0).abs() <= 16.0 * eps + 2.0 * a * a);
        }
    }

    let u = ricemath_unitary::canonical_gate(0.2_f64, 0.1, 0.0).unwrap();
    let v = ricemath_unitary::canonical_gate(0.5_f64, 0.3, 0.1).unwrap();
    let a = ricemath_unitary::invariants::makhlin_invariants(&u).unwrap();
    let b = ricemath_unitary::invariants::makhlin_invariants(&v).unwrap();
    let delta = a
        .into_iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max);
    assert!(locally_equivalent(&u, &v, delta).unwrap());
    assert!(!locally_equivalent(&u, &v, delta * 0.99).unwrap());
    assert!(locally_equivalent(&u, &u, -0.0).unwrap());
}
