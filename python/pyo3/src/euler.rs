//! The functions of the core modules `euler_zyz` and `euler_zxz`: Euler angles of a 2 x 2
//! unitary.

use pyo3::prelude::*;

export!("Compute zyz_angles; angles are in radians.", zyz_angles, zyz_angles_f32, ricemath_unitary::zyz_angles, ["u", "out"], (u: mat2));
export!("Compute u3_angles; angles are in radians.", u3_angles, u3_angles_f32, ricemath_unitary::u3_angles, ["u", "out"], (u: mat2));
export!("Compute zxz_angles; angles are in radians.", zxz_angles, zxz_angles_f32, ricemath_unitary::zxz_angles, ["u", "out"], (u: mat2));

/// Add the functions of this file to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(module; zyz_angles, zyz_angles_f32, u3_angles, u3_angles_f32, zxz_angles, zxz_angles_f32);
    Ok(())
}
