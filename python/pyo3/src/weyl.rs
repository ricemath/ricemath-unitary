//! The functions of the core modules `chamber`, `weyl`, `invariants`, `kak` and `local`: the
//! Weyl chamber, the Weyl coordinates, the Makhlin invariants and the two-qubit decompositions.

use pyo3::prelude::*;

export!("Compute weyl_chamber; phases are in radians.", weyl_chamber, weyl_chamber_f32, ricemath_unitary::weyl_chamber, ["phases", "out"], (phases: v4));
export!("Compute weyl_coordinates; coordinates are in radians.", weyl_coordinates, weyl_coordinates_f32, ricemath_unitary::weyl_coordinates, ["u", "out"], (u: mat4));
export!("Compute makhlin_invariants.", makhlin_invariants, makhlin_invariants_f32, ricemath_unitary::makhlin_invariants, ["u", "out"], (u: mat4));
export!("Compute makhlin_from_weyl; coordinates are in radians.", makhlin_from_weyl, makhlin_from_weyl_f32, ricemath_unitary::makhlin_from_weyl, ["c", "out"], (c: v3));
export!("Compute kak_decompose; angles are in radians.", kak_decompose, kak_decompose_f32, ricemath_unitary::kak_decompose, ["u", "out"], (u: mat4));
export!("Compute kron_factor; the phase is in radians.", kron_factor, kron_factor_f32, ricemath_unitary::kron_factor, ["u", "out"], (u: mat4));

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; weyl_chamber, weyl_chamber_f32, weyl_coordinates, weyl_coordinates_f32);
    add!(module; makhlin_invariants, makhlin_invariants_f32, makhlin_from_weyl, makhlin_from_weyl_f32);
    add!(module; kak_decompose, kak_decompose_f32, kron_factor, kron_factor_f32);
    Ok(())
}
