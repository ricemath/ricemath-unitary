//! Exact zero bits and symmetric eigenvector orientation for the remaining mutations.
#[cfg(test)]
mod common;

use ricemath_unitary::{Complex, Float, symmetric_unitary_eigen};

#[test]
fn zero_has_positive_zero_bits_in_both_precisions() {
    let z = Complex::<f32>::zero();
    assert_eq!(z.re.to_bits(), 0.0_f32.to_bits());
    assert_eq!(z.im.to_bits(), 0.0_f32.to_bits());
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn sorted_diagonal_phases_keep_a_proper_eigenbasis() {
    // Sorting these four distinct exact phases is an odd permutation, so the
    // returned eigenbasis must reverse one column to retain determinant +1.
    let diagonal = [
        Complex::new(0.0_f64, 1.0),
        Complex::new(1.0, 0.0),
        Complex::new(0.0, -1.0),
        Complex::new(-1.0, 0.0),
    ];
    let mut m = [[Complex::zero(); 4]; 4];
    for (i, z) in diagonal.into_iter().enumerate() {
        m[i][i] = z;
    }
    let expected = [
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let e = symmetric_unitary_eigen(&m).unwrap();
    for (row, want) in e.o.iter().zip(expected) {
        for (&x, y) in row.iter().zip(want) {
            assert!(common::close(x, y, 0.0));
        }
    }
    let m = m.map(|row| {
        row.map(|z| {
            Complex::new(
                <f32 as Float>::from_f64(z.re),
                <f32 as Float>::from_f64(z.im),
            )
        })
    });
    let e = symmetric_unitary_eigen(&m).unwrap();
    for (row, want) in e.o.iter().zip(expected) {
        for (&x, y) in row.iter().zip(want) {
            assert!(common::close(f64::from(x), y, 0.0));
        }
    }
}
