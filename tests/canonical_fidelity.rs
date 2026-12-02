//! Canonical coordinate fidelity oracle replay and independent matrix properties.
#[cfg(test)]
mod common;
use ricemath_unitary::fidelity::{
    canonical_average_gate_infidelity, canonical_overlap, canonical_process_fidelity,
};
use ricemath_unitary::{Complex, Error, Float};

fn values<T: Float>(c: [T; 3], e: [T; 3]) -> Result<[T; 4], Error> {
    let z = canonical_overlap(c, e)?;
    Ok([
        z.re,
        z.im,
        canonical_process_fidelity(c, e)?,
        canonical_average_gate_infidelity(c, e)?,
    ])
}
fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("case"))
    {
        let r: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(r[1]);
        let c = [a[0], a[1], a[2]];
        let e = [a[3], a[4], a[5]];
        if r[2] != "-" {
            for result in [
                canonical_overlap(c, e).map(|_| T::ZERO),
                canonical_process_fidelity(c, e),
                canonical_average_gate_infidelity(c, e),
            ] {
                assert!(
                    match result {
                        Err(Error::InvalidInput { name, .. }) =>
                            r[2] == format!("InvalidInput:{name}"),
                        Err(Error::NoValue { .. }) => r[2] == "NoValue",
                        _ => false,
                    },
                    "{line}"
                );
            }
            continue;
        }
        let y = values(c, e).unwrap();
        let o = common::args::<f64>(r[3]);
        let x = common::args::<f64>(r[4]);
        let scale = common::args::<f64>(r[5]);
        let k = common::args::<f64>(r[6]);
        for i in 0..4 {
            let bound = k[i] * common::eps::<T>() * scale[i];
            assert!((y[i].to_f64() - o[i]).abs() <= bound, "{line}: {y:?}");
            assert!((y[i].to_f64() - x[i]).abs() <= bound + (o[i] - x[i]).abs());
        }
        count += 1;
    }
    assert_eq!(count, 18);
}
fn properties<T: Float>() {
    for i in 0..40 {
        let c = [0.013 * f64::from(i), -0.21, 0.17].map(T::from_f64);
        let e = [-0.18, 0.007 * f64::from(i), -0.11].map(T::from_f64);
        let z = canonical_overlap(c, e).unwrap();
        let rev = canonical_overlap(e, c).unwrap();
        assert!((z - rev.conj()).abs() <= T::EPSILON);
        assert!(common::close(
            canonical_process_fidelity(c, c).unwrap(),
            T::ONE,
            0.0
        ));
        assert!(common::close(
            canonical_average_gate_infidelity(c, c).unwrap(),
            T::ZERO,
            0.0
        ));
        let mut shifted = e;
        shifted[0] = shifted[0] + T::PI;
        assert!(common::close(
            canonical_process_fidelity(c, e).unwrap(),
            canonical_process_fidelity(c, shifted).unwrap(),
            32.0
        ));
        let inf = canonical_average_gate_infidelity(c, e).unwrap();
        assert!(inf >= T::ZERO && inf <= T::from_f64(0.8));
        let [a, b, d] = c;
        let u = ricemath_unitary::canonical_gate(a, b, d).unwrap();
        let [a, b, d] = e;
        let v = ricemath_unitary::canonical_gate(a, b, d).unwrap();
        let flat = |m: [[Complex<T>; 4]; 4]| m.into_iter().flatten().collect::<Vec<_>>();
        let matrix = ricemath_unitary::average_gate_infidelity(4, &flat(u), &flat(v)).unwrap();
        let coordinate_bound = T::from_usize(32) * T::EPSILON * inf.max(T::EPSILON);
        let matrix_bound = T::from_usize(128) * T::EPSILON * matrix.max(T::EPSILON);
        assert!((inf - matrix).abs() <= coordinate_bound + matrix_bound);
    }
}
#[test]
fn coordinate_properties_both_precisions() {
    properties::<f64>();
    properties::<f32>();
}
#[test]
fn oracle_rows_both_precisions() {
    replay::<f64>(include_str!("data/canonical_fidelity.tsv"));
    replay::<f32>(include_str!("data/canonical_fidelity_f32.tsv"));
}
