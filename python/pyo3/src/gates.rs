//! The functions of the core module `gates`: the rotation gates, the canonical gate and the
//! Kronecker product.

use pyo3::prelude::*;

/// The unit note of the gate functions.
macro_rules! radians {
    () => {
        "Angles are in radians."
    };
}

export!(radians!(), rx, rx_f32, ricemath_unitary::rx, ["theta", "out"], (theta: real));
export!(radians!(), ry, ry_f32, ricemath_unitary::ry, ["theta", "out"], (theta: real));
export!(radians!(), rz, rz_f32, ricemath_unitary::rz, ["theta", "out"], (theta: real));
export!(
    radians!(),
    u3,
    u3_f32,
    ricemath_unitary::u3,
    ["theta", "phi", "lambda", "out"],
    (theta: real, phi: real, lambda_: real)
);
export!(
    radians!(),
    canonical_gate,
    canonical_gate_f32,
    ricemath_unitary::canonical_gate,
    ["a", "b", "c", "out"],
    (a: real, b: real, c: real)
);
export!("The inputs are 2 x 2 matrices.", kron, kron_f32, ricemath_unitary::kron, ["a", "b", "out"], (a: mat2, b: mat2));

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; rx, rx_f32, ry, ry_f32, rz, rz_f32, u3, u3_f32);
    add!(module; canonical_gate, canonical_gate_f32, kron, kron_f32);
    Ok(())
}
