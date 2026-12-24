//! The functions of the core modules `gates`, `euler_other`, `euler_sx`, `canonical`, `ent_power`,
//! `weyl_class`, `diamond`, `mirror`, `operator_schmidt` and `synthesis` that the first part of
//! the module did not have: the two-qubit gates, more Euler forms, the canonical-gate overlaps,
//! the Weyl class tests, the diamond distance, the mirror class and the synthesis.

use pyo3::prelude::*;

export!("Angles are in radians.", rxx, rxx_f32, ricemath_unitary::gates::rxx, ["theta", "out"], (theta: real));
export!("Angles are in radians.", ryy, ryy_f32, ricemath_unitary::gates::ryy, ["theta", "out"], (theta: real));
export!("Angles are in radians.", rzz, rzz_f32, ricemath_unitary::gates::rzz, ["theta", "out"], (theta: real));
export!("The angle is in radians.", cphase, cphase_f32, ricemath_unitary::gates::cphase, ["phi", "out"], (phi: real));
export!("Angles are in radians.", fsim, fsim_f32, ricemath_unitary::gates::fsim, ["theta", "phi", "out"], (theta: real, phi: real));
export!("Angles are in radians.", xyx_angles, xyx_angles_f32, ricemath_unitary::euler_zxz::xyx_angles, ["u", "out"], (u: mat2));
export!("Angles are in radians.", xzx_angles, xzx_angles_f32, ricemath_unitary::euler_zxz::xzx_angles, ["u", "out"], (u: mat2));
export!("Angles are in radians.", yzy_angles, yzy_angles_f32, ricemath_unitary::euler_zxz::yzy_angles, ["u", "out"], (u: mat2));
export!("Angles are in radians.", zsx_angles, zsx_angles_f32, ricemath_unitary::euler_zyz::zsx_angles, ["u", "out"], (u: mat2));
export!("Angles are in radians.", psx_angles, psx_angles_f32, ricemath_unitary::euler_zyz::psx_angles, ["u", "out"], (u: mat2));
export!("Coordinates are in radians.", entangling_power_from_weyl, entangling_power_from_weyl_f32, ricemath_unitary::invariants::entangling_power_from_weyl, ["c", "out"], (c: v3));
export!("Coordinates are in radians.", operator_entanglement_from_weyl, operator_entanglement_from_weyl_f32, ricemath_unitary::local::operator_entanglement_from_weyl, ["c", "out"], (c: v3));
export!("Coordinates are in radians.", operator_schmidt_from_weyl, operator_schmidt_from_weyl_f32, ricemath_unitary::local::operator_schmidt_from_weyl, ["c", "out"], (c: v3));
export!("Coordinates are in radians.", mirror_from_weyl, mirror_from_weyl_f32, ricemath_unitary::weyl::mirror_from_weyl, ["c", "out"], (c: v3));
export!("Angles are in radians.", three_cnot_angles, three_cnot_angles_f32, ricemath_unitary::kak::three_cnot_angles, ["c", "out"], (c: v3));
export!("Angles are in radians.", three_cnot_circuit, three_cnot_circuit_f32, ricemath_unitary::kak::three_cnot_circuit, ["angles", "out"], (angles: v3));
export!("The input is a 4 x 4 matrix.", entangling_power, entangling_power_f32, ricemath_unitary::invariants::entangling_power, ["u", "out"], (u: mat4));
export!("The input is a 4 x 4 matrix.", operator_entanglement, operator_entanglement_f32, ricemath_unitary::local::operator_entanglement, ["u", "out"], (u: mat4));
export!("Coordinates are in radians.", mirror_weyl_coordinates, mirror_weyl_coordinates_f32, ricemath_unitary::weyl::mirror_weyl_coordinates, ["u", "out"], (u: mat4));
export!("The input is a 4 x 4 matrix.", synthesize, synthesize_f32, ricemath_unitary::kak::synthesize, ["u", "out"], (u: mat4));
export!("The tolerance is not negative.", locally_equivalent, locally_equivalent_f32, ricemath_unitary::invariants::locally_equivalent, ["u", "v", "tol", "out"], (u: mat4, v: mat4, tol: real));
export!("The tolerance is not negative.", cnot_count_from_weyl, cnot_count_from_weyl_f32, ricemath_unitary::weyl::cnot_count_from_weyl, ["c", "tol", "out"], (c: v3, tol: real));
export!("The tolerance is not negative.", cnot_count, cnot_count_f32, ricemath_unitary::weyl::cnot_count, ["u", "tol", "out"], (u: mat4, tol: real));
export!("Coordinates are in radians.", is_perfect_entangler, is_perfect_entangler_f32, ricemath_unitary::weyl::is_perfect_entangler, ["c", "out"], (c: v3));
export!("The inputs are 2 x 2 unitary matrices.", diamond_distance_one_qubit, diamond_distance_one_qubit_f32, ricemath_unitary::distance::diamond_distance_one_qubit, ["u", "v", "out"], (u: mat2, v: mat2));
export!("Phases are in radians.", diamond_distance_from_phases, diamond_distance_from_phases_f32, ricemath_unitary::distance::diamond_distance_from_phases, ["phases", "phases_len", "out"], (phases: rslice));
export!("Coordinates are in radians.", canonical_overlap, canonical_overlap_f32, ricemath_unitary::fidelity::canonical_overlap, ["c", "e", "out"], (c: v3, e: v3));
export!("Coordinates are in radians.", canonical_process_fidelity, canonical_process_fidelity_f32, ricemath_unitary::fidelity::canonical_process_fidelity, ["c", "e", "out"], (c: v3, e: v3));
export!("Coordinates are in radians.", canonical_average_gate_infidelity, canonical_average_gate_infidelity_f32, ricemath_unitary::fidelity::canonical_average_gate_infidelity, ["c", "e", "out"], (c: v3, e: v3));

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; rxx, rxx_f32, ryy, ryy_f32, rzz, rzz_f32, cphase, cphase_f32, fsim, fsim_f32);
    add!(module; xyx_angles, xyx_angles_f32, xzx_angles, xzx_angles_f32, yzy_angles, yzy_angles_f32);
    add!(module; zsx_angles, zsx_angles_f32, psx_angles, psx_angles_f32);
    add!(module; entangling_power_from_weyl, entangling_power_from_weyl_f32);
    add!(module; operator_entanglement_from_weyl, operator_entanglement_from_weyl_f32);
    add!(module; operator_schmidt_from_weyl, operator_schmidt_from_weyl_f32);
    add!(module; mirror_from_weyl, mirror_from_weyl_f32, three_cnot_angles, three_cnot_angles_f32);
    add!(module; three_cnot_circuit, three_cnot_circuit_f32, entangling_power, entangling_power_f32);
    add!(module; operator_entanglement, operator_entanglement_f32);
    add!(module; mirror_weyl_coordinates, mirror_weyl_coordinates_f32, synthesize, synthesize_f32);
    add!(module; locally_equivalent, locally_equivalent_f32, cnot_count_from_weyl, cnot_count_from_weyl_f32);
    add!(module; cnot_count, cnot_count_f32, is_perfect_entangler, is_perfect_entangler_f32);
    add!(module; diamond_distance_one_qubit, diamond_distance_one_qubit_f32);
    add!(module; diamond_distance_from_phases, diamond_distance_from_phases_f32);
    add!(module; canonical_overlap, canonical_overlap_f32, canonical_process_fidelity, canonical_process_fidelity_f32);
    add!(module; canonical_average_gate_infidelity, canonical_average_gate_infidelity_f32);
    Ok(())
}
