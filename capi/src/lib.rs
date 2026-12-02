//! Stateless C interface. Matrices are row-major, with the first qubit most significant.
//! Outputs are written only on success; returned strings are static and NUL-terminated.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_unitary::{Complex, Error, EulerAngles, Float, Mat2, Mat4};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // A firmware image links one Rust static library, which must hold the handler.
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_UNITARY_OK: i32 = 0;
/// The core reported `Error::InvalidInput`.
pub const RM_UNITARY_INVALID_INPUT: i32 = 1;
/// The core reported `Error::NoValue`.
pub const RM_UNITARY_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_UNITARY_NULL_POINTER: i32 = 3;
/// A core call panicked (with the `std` feature).
pub const RM_UNITARY_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_UNITARY_UNKNOWN_ERROR: i32 = 5;
/// Maximum dimension accepted by the core slice functions.
pub const RM_UNITARY_MAX_DIM: usize = ricemath_unitary::MAX_DIM;

/// A C complex number.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryComplex<T> {
    /// Real part.
    pub re: T,
    /// Imaginary part.
    pub im: T,
}
impl<T> From<Complex<T>> for RmUnitaryComplex<T> {
    fn from(z: Complex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
impl<T> From<RmUnitaryComplex<T>> for Complex<T> {
    fn from(z: RmUnitaryComplex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
macro_rules! matrix {
    ($name:ident, $core:ident, $n:literal, $doc:literal) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> {
            /// Row-major entries, `m[row][column]`; basis index is `2 q0 + q1` for two qubits.
            pub m: [[RmUnitaryComplex<T>; $n]; $n],
        }
        impl<T: Float> From<$core<T>> for $name<T> {
            fn from(m: $core<T>) -> Self {
                let mut out = Self {
                    m: [[RmUnitaryComplex {
                        re: T::ZERO,
                        im: T::ZERO,
                    }; $n]; $n],
                };
                for (to, from) in out.m.iter_mut().flatten().zip(m.iter().flatten()) {
                    *to = (*from).into();
                }
                out
            }
        }
        impl<T: Float> From<$name<T>> for $core<T> {
            fn from(m: $name<T>) -> Self {
                let mut out = [[Complex::zero(); $n]; $n];
                for (to, from) in out.iter_mut().flatten().zip(m.m.iter().flatten()) {
                    *to = (*from).into();
                }
                out
            }
        }
    };
}
matrix!(RmUnitaryMat2, Mat2, 2, "A row-major one-qubit C matrix.");
matrix!(RmUnitaryMat4, Mat4, 4, "A row-major two-qubit C matrix.");

/// Euler decomposition angles, all in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryEulerAngles<T> {
    /// Middle rotation angle.
    pub theta: T,
    /// Last (left) rotation angle.
    pub phi: T,
    /// First (right) rotation angle.
    pub lambda: T,
    /// Global phase.
    pub phase: T,
}
impl<T> From<EulerAngles<T>> for RmUnitaryEulerAngles<T> {
    fn from(e: EulerAngles<T>) -> Self {
        Self {
            theta: e.theta,
            phi: e.phi,
            lambda: e.lambda,
            phase: e.phase,
        }
    }
}

/// Encode an error kind plus 256 times its one-based argument position, if known.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            RM_UNITARY_INVALID_INPUT
                + inputs
                    .iter()
                    .zip(1_i32..)
                    .find_map(|(input, pos)| (*input == *name).then_some(256 * pos))
                    .unwrap_or(0)
        }
        Error::NoValue { .. } => RM_UNITARY_NO_VALUE,
        _ => RM_UNITARY_UNKNOWN_ERROR,
    }
}

fn invoke<R>(inputs: &[&str], f: impl FnOnce() -> Result<R, Error>) -> Result<R, i32> {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| RM_UNITARY_PANIC)?;
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| error_code(&e, inputs))
}
macro_rules! ctype {
    (T, $t:ty) => { $t };
    (Complex, $t:ty) => { RmUnitaryComplex<$t> };
    (Mat2, $t:ty) => { RmUnitaryMat2<$t> };
    (Mat4, $t:ty) => { RmUnitaryMat4<$t> };
    (EulerAngles, $t:ty) => { RmUnitaryEulerAngles<$t> };
}
macro_rules! argument {
    (T, $t:ty) => { $t };
    ($kind:ident, $t:ty) => { *const ctype!($kind, $t) };
}
macro_rules! null {
    (T, $arg:ident) => {
        false
    };
    ($kind:ident, $arg:ident) => {
        $arg.is_null()
    };
}
macro_rules! read {
    (T, $arg:ident) => {
        $arg
    };
    ($kind:ident, $arg:ident) => {{
        // SAFETY: export checked non-null; the caller guarantees an aligned readable struct.
        let value = unsafe { $arg.read() };
        ricemath_unitary::$kind::from(value)
    }};
}
macro_rules! borrow {
    (T, $arg:ident) => {
        $arg
    };
    ($kind:ident, $arg:ident) => {
        &$arg
    };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        export!(@one $doc, $f64, f64, $module::$core, ($($arg: $kind),*) -> $out);
        export!(@one $doc, $f32, f32, $module::$core, ($($arg: $kind),*) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null inputs must point to aligned readable initialized structs. A non-null
        /// output must point to aligned writable storage. Inputs are copied before output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: argument!($kind, $t),)* out: *mut ctype!($out, $t)) -> i32 {
            if let Some((_, pos)) = [$(null!($kind, $arg),)* out.is_null()].into_iter().zip(1_i32..).find(|(is_null, _)| *is_null) {
                return RM_UNITARY_NULL_POINTER + 256 * pos;
            }
            $(let $arg = read!($kind, $arg);)*
            match invoke(&[$(stringify!($arg),)* "out"], || ricemath_unitary::$module::$core($(borrow!($kind, $arg)),*)) {
                Ok(value) => {
                    // SAFETY: checked non-null above; the caller guarantees aligned writable storage.
                    unsafe { out.write(value.into()) };
                    RM_UNITARY_OK
                }
                Err(code) => code,
            }
        }
    };
}
export!("X rotation; theta is in radians.", rm_unitary_rx, rm_unitary_rx_f32, gates::rx, (theta: T) -> Mat2);
export!("Y rotation; theta is in radians.", rm_unitary_ry, rm_unitary_ry_f32, gates::ry, (theta: T) -> Mat2);
export!("Z rotation; theta is in radians.", rm_unitary_rz, rm_unitary_rz_f32, gates::rz, (theta: T) -> Mat2);
export!("U3 gate; angles are in radians.", rm_unitary_u3, rm_unitary_u3_f32, gates::u3, (theta: T, phi: T, lambda: T) -> Mat2);
export!("Canonical gate; a, b and c are in radians.", rm_unitary_canonical_gate, rm_unitary_canonical_gate_f32, gates::canonical_gate, (a: T, b: T, c: T) -> Mat4);
export!("Kronecker product of dimensionless matrices.", rm_unitary_kron, rm_unitary_kron_f32, gates::kron, (a: Mat2, b: Mat2) -> Mat4);
export!("ZYZ decomposition; output angles are in radians.", rm_unitary_zyz_angles, rm_unitary_zyz_angles_f32, euler_zyz::zyz_angles, (u: Mat2) -> EulerAngles);
export!("U3 decomposition; output angles are in radians.", rm_unitary_u3_angles, rm_unitary_u3_angles_f32, euler_zyz::u3_angles, (u: Mat2) -> EulerAngles);
export!("ZXZ decomposition; output angles are in radians.", rm_unitary_zxz_angles, rm_unitary_zxz_angles_f32, euler_zxz::zxz_angles, (u: Mat2) -> EulerAngles);

/// Extract the kind from an encoded status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of a status kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_error_kind_name(code: i32) -> *const c_char {
    match rm_unitary_error_kind(code) {
        RM_UNITARY_OK => c"ok",
        RM_UNITARY_INVALID_INPUT => c"invalid_input",
        RM_UNITARY_NO_VALUE => c"no_value",
        RM_UNITARY_NULL_POINTER => c"null_pointer",
        RM_UNITARY_PANIC => c"panic",
        RM_UNITARY_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static NUL-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_version() -> *const c_char {
    static VERSION: [u8; ricemath_unitary::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_unitary::VERSION.len() + 1];
        let mut rest = ricemath_unitary::VERSION.as_bytes();
        let mut target = bytes.as_mut_slice();
        while let ([head, tail @ ..], [slot, slots @ ..]) = (rest, target) {
            *slot = *head;
            rest = tail;
            target = slots;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_unitary::{Complex, Error};

    macro_rules! call {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: test arguments are live aligned objects or deliberately null pointers.
            unsafe { $f($($arg),*) }
        }};
    }
    macro_rules! precision {
        ($test:ident, $t:ty, $rx:ident, $ry:ident, $rz:ident, $u3:ident, $can:ident, $kron:ident, $zyz:ident, $ua:ident, $zxz:ident) => {
            #[test]
            fn $test() -> Result<(), Error> {
                fn matrix<const N: usize>(
                    a: [[RmUnitaryComplex<$t>; N]; N],
                    b: [[Complex<$t>; N]; N],
                ) {
                    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
                        assert_eq!(x.re.to_bits(), y.re.to_bits());
                        assert_eq!(x.im.to_bits(), y.im.to_bits());
                    }
                }
                let marker = RmUnitaryMat2::from([[Complex::<$t>::new(7.0, 8.0); 2]; 2]);
                let mut out = marker;
                for theta in [0.0, 0.5, <$t as ricemath_unitary::Float>::PI] {
                    assert_eq!(call!($rx(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::rx(theta)?);
                    assert_eq!(call!($ry(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::ry(theta)?);
                    assert_eq!(call!($rz(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::rz(theta)?);
                }
                assert_eq!(call!($rx(0.0, &mut out)), 0);
                matrix(
                    out.m,
                    [
                        [Complex::one(), Complex::zero()],
                        [Complex::zero(), Complex::one()],
                    ],
                );
                assert_eq!(call!($u3(0.1, 0.2, 0.3, &mut out)), 0);
                matrix(out.m, ricemath_unitary::gates::u3(0.1, 0.2, 0.3)?);
                let mut large = RmUnitaryMat4::from([[Complex::zero(); 4]; 4]);
                assert_eq!(call!($can(0.1, 0.2, 0.3, &mut large)), 0);
                matrix(
                    large.m,
                    ricemath_unitary::gates::canonical_gate(0.1, 0.2, 0.3)?,
                );
                let a = RmUnitaryMat2::from(ricemath_unitary::gates::rx(0.5)?);
                let b = RmUnitaryMat2::from(ricemath_unitary::gates::ry(0.3)?);
                assert_eq!(call!($kron(&a, &b, &mut large)), 0);
                matrix(
                    large.m,
                    ricemath_unitary::gates::kron(&a.into(), &b.into())?,
                );
                for u in [
                    ricemath_unitary::gates::u3(0.1, 0.2, 0.3)?,
                    ricemath_unitary::gates::rz(0.7)?,
                ] {
                    let input = RmUnitaryMat2::from(u);
                    let mut angles = RmUnitaryEulerAngles {
                        theta: 7.0,
                        phi: 7.0,
                        lambda: 7.0,
                        phase: 7.0,
                    };
                    for (status, expected) in [(
                        call!($zyz(&input, &mut angles)),
                        ricemath_unitary::euler_zyz::zyz_angles(&u)?,
                    )] {
                        assert_eq!(status, 0);
                        for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase]
                            .into_iter()
                            .zip([
                                expected.theta,
                                expected.phi,
                                expected.lambda,
                                expected.phase,
                            ])
                        {
                            assert_eq!(x.to_bits(), y.to_bits());
                        }
                    }
                    assert_eq!(call!($ua(&input, &mut angles)), 0);
                    let expected = ricemath_unitary::euler_zyz::u3_angles(&u)?;
                    for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase]
                        .into_iter()
                        .zip([
                            expected.theta,
                            expected.phi,
                            expected.lambda,
                            expected.phase,
                        ])
                    {
                        assert_eq!(x.to_bits(), y.to_bits());
                    }
                    assert_eq!(call!($zxz(&input, &mut angles)), 0);
                    let expected = ricemath_unitary::euler_zxz::zxz_angles(&u)?;
                    for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase]
                        .into_iter()
                        .zip([
                            expected.theta,
                            expected.phi,
                            expected.lambda,
                            expected.phase,
                        ])
                    {
                        assert_eq!(x.to_bits(), y.to_bits());
                    }
                }
                out = marker;
                assert_eq!(call!($rx(<$t>::NAN, &mut out)), 257);
                matrix(out.m, marker.into());
                assert_eq!(call!($u3(0.1, <$t>::INFINITY, 0.3, &mut out)), 513);
                matrix(out.m, marker.into());
                let bad = RmUnitaryMat2::from([[Complex::new(<$t>::NAN, 0.0); 2]; 2]);
                let saved = large;
                assert_eq!(call!($kron(&a, &bad, &mut large)), 513);
                matrix(large.m, saved.into());
                let bad = RmUnitaryMat2::from([
                    [Complex::real(1.01), Complex::zero()],
                    [Complex::zero(), Complex::real(1.01)],
                ]);
                let mut angles = RmUnitaryEulerAngles {
                    theta: 7.0,
                    phi: 7.0,
                    lambda: 7.0,
                    phase: 7.0,
                };
                assert_eq!(call!($zyz(&bad, &mut angles)), 257);
                for x in [angles.theta, angles.phi, angles.lambda, angles.phase] {
                    assert_eq!(
                        x.to_bits(),
                        <$t as ricemath_unitary::Float>::from_f64(7.0).to_bits()
                    );
                }
                assert_eq!(call!($kron(core::ptr::null(), &b, &mut large)), 259);
                matrix(large.m, saved.into());
                assert_eq!(call!($rx(0.0, core::ptr::null_mut())), 515);
                Ok(())
            }
        };
    }
    precision!(
        double,
        f64,
        rm_unitary_rx,
        rm_unitary_ry,
        rm_unitary_rz,
        rm_unitary_u3,
        rm_unitary_canonical_gate,
        rm_unitary_kron,
        rm_unitary_zyz_angles,
        rm_unitary_u3_angles,
        rm_unitary_zxz_angles
    );
    precision!(
        single,
        f32,
        rm_unitary_rx_f32,
        rm_unitary_ry_f32,
        rm_unitary_rz_f32,
        rm_unitary_u3_f32,
        rm_unitary_canonical_gate_f32,
        rm_unitary_kron_f32,
        rm_unitary_zyz_angles_f32,
        rm_unitary_u3_angles_f32,
        rm_unitary_zxz_angles_f32
    );
    #[test]
    fn statuses_and_text() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "r"
                },
                &["u"]
            ),
            1
        );
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (513, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(rm_unitary_error_kind(code), code & 255);
            // SAFETY: the function returns a static terminated string.
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(rm_unitary_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: the function returns a static terminated version string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_unitary_version()) };
        assert_eq!(version.to_bytes(), ricemath_unitary::VERSION.as_bytes());
        assert_eq!(RM_UNITARY_MAX_DIM, 16);
    }
    #[test]
    fn layouts() {
        macro_rules! layout {
            ($t:ty, $unit:expr) => {
                assert_eq!(size_of::<RmUnitaryComplex<$t>>(), 2 * $unit);
                assert_eq!(offset_of!(RmUnitaryComplex<$t>, im), $unit);
                assert_eq!(size_of::<RmUnitaryMat2<$t>>(), 8 * $unit);
                assert_eq!(size_of::<RmUnitaryMat4<$t>>(), 32 * $unit);
                let m2 = RmUnitaryMat2::from([[Complex::<$t>::new(0.0, 0.0); 2]; 2]);
                let m4 = RmUnitaryMat4::from([[Complex::<$t>::new(0.0, 0.0); 4]; 4]);
                assert_eq!(
                    core::ptr::addr_of!(m2.m[1][0]) as usize - core::ptr::addr_of!(m2) as usize,
                    4 * $unit
                );
                assert_eq!(
                    core::ptr::addr_of!(m4.m[1][0]) as usize - core::ptr::addr_of!(m4) as usize,
                    8 * $unit
                );
                assert_eq!(size_of::<RmUnitaryEulerAngles<$t>>(), 4 * $unit);
                assert_eq!(offset_of!(RmUnitaryEulerAngles<$t>, phase), 3 * $unit);
            };
        }
        layout!(f64, 8);
        layout!(f32, 4);
    }
}
