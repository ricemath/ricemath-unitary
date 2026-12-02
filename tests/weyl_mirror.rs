//! Oracle replay and properties for Weyl coordinates of mirror gates.
#[cfg(test)]
mod common;
use ricemath_unitary::gates::canonical_gate;
use ricemath_unitary::invariants::makhlin_invariants;
use ricemath_unitary::weyl::{mirror_from_weyl, mirror_weyl_coordinates};
use ricemath_unitary::{Complex, Mat4};
use ricemath_unitary::{Error, Float};

fn mirror<T: Float>(c: [T; 3]) -> [T; 3] {
    mirror_from_weyl(c).unwrap()
}
fn properties<T: Float>() {
    let q = T::FRAC_PI_4;
    let cases = [
        ([T::ZERO; 3], [q, q, q]),
        ([q, T::ZERO, T::ZERO], [q, q, T::ZERO]),
        ([q, q, T::ZERO], [q, T::ZERO, T::ZERO]),
        ([q, q, q], [T::ZERO; 3]),
    ];
    for (c, want) in cases {
        let got = mirror(c);
        for i in 0..3 {
            assert!(common::close(got[i], want[i], 256.0));
        }
    }
    let c = [T::from_f64(0.51), T::from_f64(0.31), T::from_f64(-0.12)];
    let twice = mirror(mirror(c));
    for i in 0..3 {
        assert!(common::close(twice[i], c[i], 512.0));
    }
    let u = canonical_gate(c[0], c[1], c[2]).unwrap();
    let mut sw: Mat4<T> = [[Complex::zero(); 4]; 4];
    sw[0][0] = Complex::one();
    sw[1][2] = Complex::one();
    sw[2][1] = Complex::one();
    sw[3][3] = Complex::one();
    let us = common::mul4(&u, &sw);
    let out = mirror_weyl_coordinates(&u).unwrap();
    let a = makhlin_invariants(&us).unwrap();
    let b = makhlin_invariants(&canonical_gate(out[0], out[1], out[2]).unwrap()).unwrap();
    for i in 0..3 {
        assert!(common::close(a[i], b[i], 2048.0));
    }
}
#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}
#[test]
fn invalid_coordinates_name_c() {
    assert!(matches!(
        mirror_from_weyl([f64::NAN, 0.0, 0.0]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        mirror_from_weyl([0.2, 0.3, 0.0]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}

#[test]
fn oracle_rows_both_types() {
    replay::<f64>(include_str!("data/weyl_mirror.tsv"));
    replay::<f32>(include_str!("data/weyl_mirror_f32.tsv"));
}

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|x| !x.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[4] != "-" {
            let nums: Vec<T> = fields[2]
                .split(';')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let mut u = [[Complex::zero(); 4]; 4];
            for k in 0..16 {
                u[k / 4][k % 4] = Complex::new(nums[2 * k], nums[2 * k + 1]);
            }
            assert!(matches!(
                mirror_weyl_coordinates(&u),
                Err(Error::InvalidInput { name: "u", .. })
            ));
            continue;
        }
        let want: Vec<T> = fields[5]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = if fields[0] == "mirror_from_weyl" {
            let c: Vec<T> = fields[2]
                .split(';')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            mirror_from_weyl([c[0], c[1], c[2]]).unwrap()
        } else {
            let nums: Vec<T> = fields[2]
                .split(';')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let mut u = [[Complex::zero(); 4]; 4];
            for k in 0..16 {
                u[k / 4][k % 4] = Complex::new(nums[2 * k], nums[2 * k + 1]);
            }
            mirror_weyl_coordinates(&u).unwrap()
        };
        for i in 0..3 {
            assert!(
                common::close(got[i], want[i], 8192.0),
                "{line}: {got:?} != {want:?}"
            );
        }
    }
}
