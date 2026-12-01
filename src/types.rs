//! The shared types: the matrix types, the largest dimension, and the result types of the
//! function modules.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition.

use crate::complex::Complex;

/// A one-qubit operator: a `2 x 2` complex matrix, row-major (`m[row][column]`).
pub type Mat2<T> = [[Complex<T>; 2]; 2];

/// A two-qubit operator: a `4 x 4` complex matrix, row-major. The basis state `|q0 q1>` has
/// the index `2 q0 + q1` (the first qubit is the most significant), so
/// `kron(a, b)[2p + r][2q + s] = a[p][q] b[r][s]`.
pub type Mat4<T> = [[Complex<T>; 4]; 4];

/// A real `4 x 4` matrix, row-major.
pub type RealMat4<T> = [[T; 4]; 4];

/// The largest dimension `d` of a `d x d` operator that the slice functions accept (4 qubits).
pub const MAX_DIM: usize = 16;

/// The angles of a one-qubit Euler decomposition, in radians.
///
/// Each decomposition function states the product that these angles give. The ranges:
/// `theta` in `[0, pi]`; `phi`, `lambda` and `phase` in `(-pi, pi]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EulerAngles<T> {
    /// The middle rotation angle.
    pub theta: T,
    /// The angle of the last (left) rotation.
    pub phi: T,
    /// The angle of the first (right) rotation.
    pub lambda: T,
    /// The global phase.
    pub phase: T,
}

/// A two-qubit operator as a global phase and two one-qubit operators:
/// `u = e^(i phase) kron(a, b)`, with `a` and `b` in `SU(2)` (determinant 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LocalFactors<T> {
    /// The global phase, in `(-pi, pi]`.
    pub phase: T,
    /// The operator on the first qubit.
    pub a: Mat2<T>,
    /// The operator on the second qubit.
    pub b: Mat2<T>,
}

/// The KAK decomposition of a two-qubit operator:
/// `u = e^(i phase) kron(a0, a1) canonical_gate(c[0], c[1], c[2]) kron(b0, b1)`, with
/// `a0`, `a1`, `b0`, `b1` in `SU(2)` and `c` in the Weyl chamber
/// `pi/4 >= c[0] >= c[1] >= |c[2]|`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KakDecomposition<T> {
    /// The global phase, in `(-pi, pi]`.
    pub phase: T,
    /// The left operator on the first qubit.
    pub a0: Mat2<T>,
    /// The left operator on the second qubit.
    pub a1: Mat2<T>,
    /// The Weyl chamber coordinates.
    pub c: [T; 3],
    /// The right operator on the first qubit.
    pub b0: Mat2<T>,
    /// The right operator on the second qubit.
    pub b1: Mat2<T>,
}

/// The eigen decomposition of a symmetric unitary `4 x 4` matrix:
/// `m = O diag(e^(i phases)) O^T`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SymmetricEigen<T> {
    /// The eigenvalue phases, ascending in `[-pi, pi]`.
    pub phases: [T; 4],
    /// The real orthogonal matrix of the eigenvectors (column `k` for `phases[k]`), with
    /// determinant 1.
    pub o: RealMat4<T>,
}

/// One step of the reduction of raw coordinates to the Weyl chamber (module `chamber`). The
/// module doc of `chamber` gives the gate identity of each step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChamberMove {
    /// No step (fills the unused places of the list).
    #[default]
    None,
    /// The coordinate `axis` (0, 1, 2) becomes `x - k pi/2`.
    Shift {
        /// The coordinate.
        axis: usize,
        /// The number of quarter turns `pi/2` taken off.
        k: i32,
    },
    /// The coordinates `i < j` change places.
    Swap {
        /// The first coordinate.
        i: usize,
        /// The second coordinate.
        j: usize,
    },
    /// The coordinates `i < j` change sign.
    Flip {
        /// The first coordinate.
        i: usize,
        /// The second coordinate.
        j: usize,
    },
}

/// The largest number of steps of a chamber reduction.
pub const MAX_MOVES: usize = 10;

/// The result of the reduction of magic-basis phases to the Weyl chamber.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChamberReduction<T> {
    /// The half phases after the adjustment that makes their sum 0.
    pub theta: [T; 4],
    /// The raw coordinates `((t0 + t1)/2, (t1 + t3)/2, (t0 + t3)/2)`.
    pub raw: [T; 3],
    /// The Weyl chamber coordinates: `pi/4 >= c[0] >= c[1] >= |c[2]|` (`c[0]` can be above
    /// `pi/4` by at most `2^12 eps`, see the module doc of `chamber`).
    pub c: [T; 3],
    /// The steps, in order; `moves[..count]` are used.
    pub moves: [ChamberMove; MAX_MOVES],
    /// The number of steps.
    pub count: usize,
}

#[cfg(test)]
mod tests {
    use super::{
        ChamberMove, ChamberReduction, EulerAngles, KakDecomposition, LocalFactors, MAX_DIM,
        MAX_MOVES, Mat2, SymmetricEigen,
    };
    use crate::complex::Complex;

    #[test]
    fn types() {
        assert_eq!(MAX_DIM, 16);
        let e = EulerAngles::<f64>::default();
        assert!(e.theta.to_bits() == 0 && e.phase.to_bits() == 0);
        let m: Mat2<f32> = [
            [Complex::one(), Complex::zero()],
            [Complex::zero(), Complex::one()],
        ];
        let l = LocalFactors {
            phase: 0.0_f32,
            a: m,
            b: m,
        };
        assert_eq!(l.a, l.b);
        let k = KakDecomposition::<f64>::default();
        assert_eq!(k.c.len(), 3);
        assert_eq!(SymmetricEigen::<f32>::default().phases.len(), 4);
        let r = ChamberReduction::<f64>::default();
        assert_eq!(r.moves.len(), MAX_MOVES);
        assert_eq!(r.moves[0], ChamberMove::None);
        assert_ne!(
            ChamberMove::Swap { i: 0, j: 1 },
            ChamberMove::Flip { i: 0, j: 1 }
        );
        assert_ne!(ChamberMove::Shift { axis: 0, k: 1 }, ChamberMove::None);
    }
}
