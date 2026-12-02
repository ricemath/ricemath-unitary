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
                fn matrix<const N: usize>(a: [[RmUnitaryComplex<$t>; N]; N], b: [[Complex<$t>; N]; N]) {
                    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
                        assert_eq!(x.re.to_bits(), y.re.to_bits());
                        assert_eq!(x.im.to_bits(), y.im.to_bits());
                    }
                }
                let marker = RmUnitaryMat2::from([[Complex::new(7.0 as $t, 8.0 as $t); 2]; 2]);
                let mut out = marker;
                for theta in [0.0 as $t, 0.5 as $t, <$t as ricemath_unitary::Float>::PI] {
                    assert_eq!(call!($rx(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::rx(theta)?);
                    assert_eq!(call!($ry(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::ry(theta)?);
                    assert_eq!(call!($rz(theta, &mut out)), 0);
                    matrix(out.m, ricemath_unitary::gates::rz(theta)?);
                }
                assert_eq!(call!($rx(0.0, &mut out)), 0);
                matrix(out.m, [[Complex::one(), Complex::zero()], [Complex::zero(), Complex::one()]]);
                assert_eq!(call!($u3(0.1, 0.2, 0.3, &mut out)), 0);
                matrix(out.m, ricemath_unitary::gates::u3(0.1, 0.2, 0.3)?);
                let mut large = RmUnitaryMat4::from([[Complex::zero(); 4]; 4]);
                assert_eq!(call!($can(0.1, 0.2, 0.3, &mut large)), 0);
                matrix(large.m, ricemath_unitary::gates::canonical_gate(0.1, 0.2, 0.3)?);
                let a = RmUnitaryMat2::from(ricemath_unitary::gates::rx(0.5)?);
                let b = RmUnitaryMat2::from(ricemath_unitary::gates::ry(0.3)?);
                assert_eq!(call!($kron(&a, &b, &mut large)), 0);
                matrix(large.m, ricemath_unitary::gates::kron(&a.into(), &b.into())?);
                for u in [ricemath_unitary::gates::u3(0.1, 0.2, 0.3)?, ricemath_unitary::gates::rz(0.7)?] {
                    let input = RmUnitaryMat2::from(u);
                    let mut angles = RmUnitaryEulerAngles { theta: 7.0, phi: 7.0, lambda: 7.0, phase: 7.0 };
                    for (status, expected) in [
                        (call!($zyz(&input, &mut angles)), ricemath_unitary::euler_zyz::zyz_angles(&u)?),
                    ] {
                        assert_eq!(status, 0);
                        for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase].into_iter().zip([expected.theta, expected.phi, expected.lambda, expected.phase]) { assert_eq!(x.to_bits(), y.to_bits()); }
                    }
                    assert_eq!(call!($ua(&input, &mut angles)), 0);
                    let expected = ricemath_unitary::euler_zyz::u3_angles(&u)?;
                    for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase].into_iter().zip([expected.theta, expected.phi, expected.lambda, expected.phase]) { assert_eq!(x.to_bits(), y.to_bits()); }
                    assert_eq!(call!($zxz(&input, &mut angles)), 0);
                    let expected = ricemath_unitary::euler_zxz::zxz_angles(&u)?;
                    for (x, y) in [angles.theta, angles.phi, angles.lambda, angles.phase].into_iter().zip([expected.theta, expected.phi, expected.lambda, expected.phase]) { assert_eq!(x.to_bits(), y.to_bits()); }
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
                let bad = RmUnitaryMat2::from([[Complex::real(1.01), Complex::zero()], [Complex::zero(), Complex::real(1.01)]]);
                let mut angles = RmUnitaryEulerAngles { theta: 7.0, phi: 7.0, lambda: 7.0, phase: 7.0 };
                assert_eq!(call!($zyz(&bad, &mut angles)), 257);
                for x in [angles.theta, angles.phi, angles.lambda, angles.phase] { assert_eq!(x.to_bits(), (7.0 as $t).to_bits()); }
                assert_eq!(call!($kron(core::ptr::null(), &b, &mut large)), 259);
                matrix(large.m, saved.into());
                assert_eq!(call!($rx(0.0, core::ptr::null_mut())), 515);
                Ok(())
            }
        };
    }
    precision!(double, f64, rm_unitary_rx, rm_unitary_ry, rm_unitary_rz, rm_unitary_u3, rm_unitary_canonical_gate, rm_unitary_kron, rm_unitary_zyz_angles, rm_unitary_u3_angles, rm_unitary_zxz_angles);
    precision!(single, f32, rm_unitary_rx_f32, rm_unitary_ry_f32, rm_unitary_rz_f32, rm_unitary_u3_f32, rm_unitary_canonical_gate_f32, rm_unitary_kron_f32, rm_unitary_zyz_angles_f32, rm_unitary_u3_angles_f32, rm_unitary_zxz_angles_f32);
    #[test]
    fn statuses_and_text() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "r" }, &["u"]), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (513, c"invalid_input"), (99, c"unknown")] {
            assert_eq!(rm_unitary_error_kind(code), code & 255);
            // SAFETY: the function returns a static terminated string.
            assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_unitary_error_kind_name(code)) }, name);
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
                let m2 = RmUnitaryMat2::from([[Complex::new(0.0 as $t, 0.0 as $t); 2]; 2]);
                let m4 = RmUnitaryMat4::from([[Complex::new(0.0 as $t, 0.0 as $t); 4]; 4]);
                assert_eq!(core::ptr::addr_of!(m2.m[1][0]) as usize - core::ptr::addr_of!(m2) as usize, 4 * $unit);
                assert_eq!(core::ptr::addr_of!(m4.m[1][0]) as usize - core::ptr::addr_of!(m4) as usize, 8 * $unit);
                assert_eq!(size_of::<RmUnitaryEulerAngles<$t>>(), 4 * $unit);
                assert_eq!(offset_of!(RmUnitaryEulerAngles<$t>, phase), 3 * $unit);
            };
        }
        layout!(f64, 8);
        layout!(f32, 4);
    }
}
