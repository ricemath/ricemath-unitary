//! The functions of the core modules `overlap`, `fidelity` and `distance`: the slice functions of
//! row-major `d x d` operators.

use pyo3::prelude::*;

export!(
    "The operator is row-major.",
    unitarity_defect,
    unitarity_defect_f32,
    ricemath_unitary::unitarity_defect,
    ["d", "u", "u_len", "out"],
    (d: dim, u: slice)
);

/// Export a slice function with the two row-major operator arguments `u` and `v`.
macro_rules! export_uv {
    ($f64:ident, $f32:ident, $core:path) => {
        export!(
            "The operators are row-major.",
            $f64,
            $f32,
            $core,
            ["d", "u", "u_len", "v", "v_len", "out"],
            (d: dim, u: slice, v: slice)
        );
    };
}

export_uv!(
    trace_overlap,
    trace_overlap_f32,
    ricemath_unitary::trace_overlap
);
export_uv!(
    process_fidelity,
    process_fidelity_f32,
    ricemath_unitary::process_fidelity
);
export_uv!(
    average_gate_fidelity,
    average_gate_fidelity_f32,
    ricemath_unitary::average_gate_fidelity
);
export_uv!(
    average_gate_infidelity,
    average_gate_infidelity_f32,
    ricemath_unitary::average_gate_infidelity
);
export_uv!(
    frobenius_distance,
    frobenius_distance_f32,
    ricemath_unitary::frobenius_distance
);
export_uv!(
    phase_invariant_distance,
    phase_invariant_distance_f32,
    ricemath_unitary::phase_invariant_distance
);

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; unitarity_defect, unitarity_defect_f32, trace_overlap, trace_overlap_f32);
    add!(module; process_fidelity, process_fidelity_f32, average_gate_fidelity, average_gate_fidelity_f32);
    add!(module; average_gate_infidelity, average_gate_infidelity_f32);
    add!(module; frobenius_distance, frobenius_distance_f32);
    add!(module; phase_invariant_distance, phase_invariant_distance_f32);
    Ok(())
}
