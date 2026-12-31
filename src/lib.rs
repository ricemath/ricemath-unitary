//! Unitary gate math for `f32` and `f64`: one-qubit Euler decompositions, two-qubit Weyl
//! chamber coordinates, local invariants and the KAK decomposition, gate fidelities and
//! unitary distances.
//!
//! The one-qubit rotations, the `U3` gate, the canonical gate `exp(i (a XX + b YY + c ZZ))`
//! and the Kronecker product; the special unitary part of a two-qubit operator and the
//! magic basis; the eigen decomposition of a symmetric unitary matrix (a joint Jacobi
//! method); the reduction to the Weyl chamber; the unitarity defect and the trace overlap
//! `Tr(U^dagger V)`, the ZYZ, ZXZ and `U3` Euler angles, the Weyl
//! chamber coordinates, the Makhlin invariants, the KAK decomposition, the process and
//! average gate fidelities and the distances. Every function returns a value or an
//! [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! One-qubit operators are [`Mat2`] and two-qubit operators [`Mat4`] arrays of [`Complex`]
//! entries, row-major; the fidelity and distance functions take row-major slices of
//! `d * d` entries, `d` up to [`MAX_DIM`]. Angles are in radians.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! All functions are available at the crate root and through their public modules.
//!
//! ```
//! use ricemath_unitary as unitary;
//! let u = unitary::ry(0.3_f64)?;
//! unitary::zyz_angles(&u)?;
//! unitary::zxz_angles(&u)?;
//! unitary::u3_angles(&u)?;
//! let local = unitary::kron(&u, &u)?;
//! unitary::weyl_coordinates(&local)?;
//! unitary::makhlin_invariants(&local)?;
//! unitary::makhlin_from_weyl([0.0_f64; 3])?;
//! unitary::kron_factor(&local)?;
//! unitary::kak_decompose(&local)?;
//! let entries: [unitary::Complex<f64>; 4] = core::array::from_fn(|i| {
//!     *u.iter().flatten().nth(i).unwrap()
//! });
//! unitary::process_fidelity(2, &entries, &entries)?;
//! unitary::average_gate_fidelity(2, &entries, &entries)?;
//! unitary::average_gate_infidelity(2, &entries, &entries)?;
//! unitary::frobenius_distance(2, &entries, &entries)?;
//! unitary::phase_invariant_distance(2, &entries, &entries)?;
//! # Ok::<(), unitary::Error>(())
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_unitary::{canonical_gate, special_unitary, symmetric_unitary_eigen, weyl_chamber};
//! // The Weyl chamber coordinates of a canonical gate, with the seed functions.
//! let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
//! let (x, _) = special_unitary(&u).unwrap();
//! let y = ricemath_unitary::magic_basis(&x).unwrap();
//! let mut m = [[ricemath_unitary::Complex::zero(); 4]; 4];
//! for i in 0..4 {
//!     for j in 0..4 {
//!         for k in 0..4 {
//!             m[i][j] = m[i][j] + y[k][i] * y[k][j];
//!         }
//!     }
//! }
//! let e = symmetric_unitary_eigen(&m).unwrap();
//! let c = weyl_chamber(e.phases).unwrap().c;
//! assert!((c[0] - 0.5).abs() < 1e-14 && (c[1] - 0.25).abs() < 1e-14);
//! assert!((c[2] + 0.125).abs() < 1e-14);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod complex;
mod error;
mod float;
mod linalg;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    target_arch = "aarch64",
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod types;

pub mod batch;
pub mod chamber;
pub mod distance;
pub mod euler_zxz;
pub mod euler_zyz;
pub mod fidelity;
pub mod gates;
pub mod invariants;
pub mod kak;
pub mod local;
pub mod overlap;
pub mod special;
pub mod symunitary;
pub mod weyl;

#[cfg(feature = "simd")]
pub use batch::force_scalar_kernel;
pub use batch::{
    BatchError, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch,
};
pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{
    ChamberMove, ChamberReduction, EulerAngles, KakDecomposition, LocalFactors, MAX_DIM, MAX_MOVES,
    Mat2, Mat4, RealMat4, SymmetricEigen,
};

// Root-level re-exports of all public functions.
pub use chamber::weyl_chamber;
pub use distance::{frobenius_distance, phase_invariant_distance};
pub use euler_zxz::zxz_angles;
pub use euler_zyz::{u3_angles, zyz_angles};
pub use fidelity::{average_gate_fidelity, average_gate_infidelity, process_fidelity};
pub use gates::{canonical_gate, kron, rx, ry, rz, u3};
pub use invariants::{makhlin_from_weyl, makhlin_invariants};
pub use kak::kak_decompose;
pub use local::kron_factor;
pub use overlap::{trace_overlap, unitarity_defect};
pub use special::{from_magic_basis, magic_basis, special_unitary};
pub use symunitary::symmetric_unitary_eigen;
pub use weyl::weyl_coordinates;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.1.2");
        assert!(include_str!("../CITATION.cff").contains("\nversion: 0.1.2\n"));
        assert!(
            include_str!("../Cargo.lock")
                .contains("name = \"ricemath-unitary\"\nversion = \"0.1.2\"\n")
        );
    }
}
