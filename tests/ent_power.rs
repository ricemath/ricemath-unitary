//! Entangling power oracle replay and local equivalence properties.
#[cfg(test)]
mod common;
use ricemath_unitary::invariants::{
    entangling_power, entangling_power_from_weyl, locally_equivalent,
};
use ricemath_unitary::{Complex, Error, Float, Mat4};

fn matrix<T: Float>(a: &[T]) -> Mat4<T> {
    core::array::from_fn(|i| {
        core::array::from_fn(|j| Complex::new(a[8 * i + 2 * j], a[8 * i + 2 * j + 1]))
    })
}
fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = r[2]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let result = match r[0] {
            "entangling_power_from_weyl" => entangling_power_from_weyl([a[0], a[1], a[2]]),
            "entangling_power" => entangling_power(&matrix(&a)),
            "locally_equivalent" => locally_equivalent(&matrix(&a), &matrix(&a[32..]), a[64])
                .map(|b| if b { T::ONE } else { T::ZERO }),
            _ => panic!("unknown function"),
        };
        if r[3] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput {name,..}) if r[3] == format!("InvalidInput:{name}"))
            );
            continue;
        }
        let y = result.unwrap().to_f64();
        let o: f64 = r[4].parse().unwrap();
        let bound =
            r[5].parse::<f64>().unwrap() * r[6].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        if r[0] == "locally_equivalent" {
            assert_eq!(y.to_bits(), o.to_bits());
        } else {
            assert!((y - o).abs() <= bound, "{line}: {y}");
            let x: f64 = r[7].parse().unwrap();
            assert!((y - x).abs() <= bound + (o - x).abs());
        }
        count += 1;
    }
    assert!(count > 100);
}
#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/ent_power.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/ent_power_f32.tsv"));
}
fn properties<T: Float>() {
    let perm = |cols: [usize; 4]| {
        core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                if cols[i] == j {
                    Complex::<T>::one()
                } else {
                    Complex::zero()
                }
            })
        })
    };
    let identity = perm([0, 1, 2, 3]);
    let cnot = perm([0, 1, 3, 2]);
    let swap = perm([0, 2, 1, 3]);
    let mut cz = identity;
    cz[3][3] = -Complex::<T>::one();
    for (u, want) in [(identity, 0.0), (cnot, 2.0 / 9.0), (swap, 0.0)] {
        assert!(
            (entangling_power(&u).unwrap().to_f64() - want).abs() <= 64.0 * T::EPSILON.to_f64()
        );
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
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn tolerance_boundaries() {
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
