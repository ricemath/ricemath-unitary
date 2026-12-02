//! Diamond-norm distance of unitary channels: oracle replay and properties.
#[cfg(test)]
mod common;
use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::{Complex, Error, Float, Mat2};

fn m2<T: Float>(a: &[T]) -> Mat2<T> {
    let z = common::cm(a);
    [[z[0], z[1]], [z[2], z[3]]]
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(r[2]);
        let result = match r[0] {
            "diamond_distance_from_phases" => diamond_distance_from_phases(&a),
            "diamond_distance_one_qubit" => diamond_distance_one_qubit(&m2(&a), &m2(&a[8..])),
            _ => panic!("unknown function"),
        };
        if r[3] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput {name,..}) if r[3] == format!("InvalidInput:{name}")),
                "{line}"
            );
            continue;
        }
        let y = result.unwrap().to_f64();
        let o: f64 = common::num(r[4]);
        let bound = common::num(r[5]) * common::num(r[6]) * common::eps::<T>();
        assert!((y - o).abs() <= bound, "{line}: {y}");
        let x: f64 = common::num(r[7]);
        assert!((y - x).abs() <= bound + (o - x).abs(), "{line}: {y}");
        count += 1;
    }
    assert!(count >= 35);
}

fn properties<T: Float>() {
    let one = Complex::<T>::one();
    let zero = Complex::<T>::zero();
    let eye = [[one, zero], [zero, one]];
    assert!(diamond_distance_one_qubit(&eye, &eye).unwrap().abs() <= T::EPSILON);
    let rz = |t: f64| -> Mat2<T> {
        let h = T::from_f64(t / 2.0);
        [[Complex::cis(-h), zero], [zero, Complex::cis(h)]]
    };
    for t in [1e-3, 0.5, 2.0, 3.0] {
        let d = diamond_distance_one_qubit(&rz(t), &eye).unwrap();
        assert!(
            common::close(d, T::from_f64(2.0 * (t / 2.0).sin()), 64.0),
            "{t} {}",
            d.to_f64()
        );
        // Global phase does not change the distance.
        let g = Complex::cis(T::from_f64(0.7));
        let mut v = rz(t);
        for row in &mut v {
            for z in row.iter_mut() {
                *z = *z * g;
            }
        }
        let e = diamond_distance_one_qubit(&rz(t), &v).unwrap();
        assert!(e.abs() <= T::from_f64(64.0) * T::EPSILON);
        let w = diamond_distance_one_qubit(&v, &eye).unwrap();
        assert!(common::close(w, d, 64.0));
        assert!((0.0..=2.0).contains(&d.to_f64()));
    }
    let big =
        diamond_distance_from_phases(&[T::ZERO, T::from_f64(2.5), T::from_f64(-2.5)]).unwrap();
    assert!(common::close(big, T::TWO, 4.0));
}

#[test]
fn oracle_rows_and_properties() {
    replay::<f64>(include_str!("data/diamond.tsv"));
    replay::<f32>(include_str!("data/diamond_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
    let a = diamond_distance_from_phases(&[0.0_f32, 1.3, 2.1]).unwrap();
    let b = diamond_distance_from_phases(&[0.0_f64, 1.3, 2.1]).unwrap();
    assert!((f64::from(a) - b).abs() <= 1e-6);
}
