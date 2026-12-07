//! The functions of the core modules `overlap`, `fidelity` and `distance`: the slice functions of
//! row-major `d x d` operators.

use pyo3::prelude::*;

export!(
    "Compute unitarity_defect of a row-major operator.",
    unitarity_defect,
    unitarity_defect_f32,
    ricemath_unitary::unitarity_defect,
    ["d", "u", "u_len", "out"],
    (d: dim, u: slice)
);

/// Export a slice function with the two operator arguments `u` and `v`.
macro_rules! export_uv {
    ($doc:literal, $f64:ident, $f32:ident, $core:path) => {
        export!(
            $doc,
            $f64,
            $f32,
            $core,
            ["d", "u", "u_len", "v", "v_len", "out"],
            (d: dim, u: slice, v: slice)
        );
    };
}

export_uv!(
    "Compute trace_overlap of row-major operators.",
    trace_overlap,
    trace_overlap_f32,
    ricemath_unitary::trace_overlap
);
export_uv!(
    "Compute process_fidelity.",
    process_fidelity,
    process_fidelity_f32,
    ricemath_unitary::process_fidelity
);
export_uv!(
    "Compute average_gate_fidelity.",
    average_gate_fidelity,
    average_gate_fidelity_f32,
    ricemath_unitary::average_gate_fidelity
);
export_uv!(
    "Compute average_gate_infidelity.",
    average_gate_infidelity,
    average_gate_infidelity_f32,
    ricemath_unitary::average_gate_infidelity
);
export_uv!(
    "Compute frobenius_distance.",
    frobenius_distance,
    frobenius_distance_f32,
    ricemath_unitary::frobenius_distance
);
export_uv!(
    "Compute phase_invariant_distance.",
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
