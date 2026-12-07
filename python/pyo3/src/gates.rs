//! The functions of the core module `gates`: the rotation gates, the canonical gate and the
//! Kronecker product.

use pyo3::prelude::*;

export!("Compute rx; theta is in radians.", rx, rx_f32, ricemath_unitary::rx, ["theta", "out"], (theta: real));
export!("Compute ry; theta is in radians.", ry, ry_f32, ricemath_unitary::ry, ["theta", "out"], (theta: real));
export!("Compute rz; theta is in radians.", rz, rz_f32, ricemath_unitary::rz, ["theta", "out"], (theta: real));
export!(
    "Compute u3; angles are in radians.",
    u3,
    u3_f32,
    ricemath_unitary::u3,
    ["theta", "phi", "lambda", "out"],
    (theta: real, phi: real, lambda_: real)
);
export!(
    "Compute canonical_gate; coordinates are in radians.",
    canonical_gate,
    canonical_gate_f32,
    ricemath_unitary::canonical_gate,
    ["a", "b", "c", "out"],
    (a: real, b: real, c: real)
);
export!("Compute kron of two 2 x 2 matrices.", kron, kron_f32, ricemath_unitary::kron, ["a", "b", "out"], (a: mat2, b: mat2));

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; rx, rx_f32, ry, ry_f32, rz, rz_f32, u3, u3_f32);
    add!(module; canonical_gate, canonical_gate_f32, kron, kron_f32);
    Ok(())
}
