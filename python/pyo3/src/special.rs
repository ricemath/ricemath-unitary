//! The functions of the core modules `special` and `symunitary`: the special unitary part, the
//! magic basis and the symmetric unitary eigen decomposition.

use pyo3::prelude::*;

export!("Compute special_unitary; the phase is in radians.", special_unitary, special_unitary_f32, ricemath_unitary::special_unitary, ["u", "out", "phase"], (u: mat4));
export!("Compute magic_basis.", magic_basis, magic_basis_f32, ricemath_unitary::magic_basis, ["u", "out"], (u: mat4));
export!("Compute from_magic_basis.", from_magic_basis, from_magic_basis_f32, ricemath_unitary::from_magic_basis, ["y", "out"], (y: mat4));
export!(
    "Compute symmetric_unitary_eigen; phases are in radians.",
    symmetric_unitary_eigen,
    symmetric_unitary_eigen_f32,
    ricemath_unitary::symmetric_unitary_eigen,
    ["m", "out"],
    (m: mat4)
);

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; special_unitary, special_unitary_f32, magic_basis, magic_basis_f32);
    add!(module; from_magic_basis, from_magic_basis_f32);
    add!(module; symmetric_unitary_eigen, symmetric_unitary_eigen_f32);
    Ok(())
}
