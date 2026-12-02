#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_unitary::{gates, Float};
    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }
    fn matrix<T: Float, const N: usize>(m: [[ricemath_unitary::Complex<T>; N]; N]) -> Vec<f64> {
        m.into_iter().flatten().flat_map(|z| [z.re.to_f64(), z.im.to_f64()]).collect()
    }
    fn check<T: Float>(id: u32, args: &[f64], expected: Vec<f64>) {
        let mut out = vec![99.0];
        call::<T>(id, args, &mut out).unwrap();
        assert_eq!(bits(&out), bits(&expected), "function {id}");
    }
    fn fixed<T: Float>() {
        let t = T::from_f64;
        let u = gates::rx(t(0.5)).unwrap();
        let v = gates::canonical_gate(t(0.1), t(0.2), t(0.3)).unwrap();
        let ui = matrix(gates::rx(0.5_f64).unwrap());
        let vi = matrix(gates::canonical_gate(0.1_f64, 0.2, 0.3).unwrap());
        let rounded = read_matrix::<T, 4>(&mut vi.iter().copied().map(t));
        for (id, expected) in [(13, gates::rx(t(0.5))), (14, gates::ry(t(0.5))), (15, gates::rz(t(0.5)))] {
            check::<T>(id, &[0.5], matrix(expected.unwrap()));
        }
        check::<T>(2, &[0.1, 0.2, 0.3], matrix(v));
        check::<T>(19, &[0.1, 0.2, 0.3], matrix(gates::u3(t(0.1), t(0.2), t(0.3)).unwrap()));
        check::<T>(6, &[ui.clone(), ui.clone()].concat(), matrix(gates::kron(&u, &u).unwrap()));
        for (id, e) in [(20, ricemath_unitary::euler_zyz::u3_angles(&u)), (24, ricemath_unitary::euler_zxz::zxz_angles(&u)), (25, ricemath_unitary::euler_zyz::zyz_angles(&u))] {
            let e = e.unwrap();
            check::<T>(id, &ui, [e.theta, e.phi, e.lambda, e.phase].map(Float::to_f64).to_vec());
        }
        for (id, m) in [(4, ricemath_unitary::special::from_magic_basis(&rounded)), (8, ricemath_unitary::special::magic_basis(&rounded))] {
            check::<T>(id, &vi, matrix(m.unwrap()));
        }
        for (id, c) in [(10, ricemath_unitary::invariants::makhlin_invariants(&rounded)), (23, ricemath_unitary::weyl::weyl_coordinates(&rounded))] {
            check::<T>(id, &vi, c.unwrap().map(Float::to_f64).to_vec());
        }
        check::<T>(9, &[0.1, 0.2, 0.3], ricemath_unitary::invariants::makhlin_from_weyl([t(0.1), t(0.2), t(0.3)]).unwrap().map(Float::to_f64).to_vec());
        let (x, g) = ricemath_unitary::special::special_unitary(&rounded).unwrap();
        check::<T>(16, &vi, [matrix(x), vec![g.to_f64()]].concat());
        let e = ricemath_unitary::symunitary::symmetric_unitary_eigen(&rounded).unwrap();
        check::<T>(17, &vi, e.phases.into_iter().chain(e.o.into_iter().flatten()).map(Float::to_f64).collect());
        let k = ricemath_unitary::kak::kak_decompose(&rounded).unwrap();
        check::<T>(5, &vi, [vec![k.phase.to_f64()], matrix(k.a0), matrix(k.a1), k.c.map(Float::to_f64).to_vec(), matrix(k.b0), matrix(k.b1)].concat());
        let product = matrix(gates::kron(&gates::rx(0.5_f64).unwrap(), &gates::rx(0.5_f64).unwrap()).unwrap());
        let p = read_matrix::<T, 4>(&mut product.iter().copied().map(t));
        let l = ricemath_unitary::local::kron_factor(&p).unwrap();
        check::<T>(7, &product, [vec![l.phase.to_f64()], matrix(l.a), matrix(l.b)].concat());
        let c = ricemath_unitary::chamber::weyl_chamber([t(0.3), t(-0.1), t(0.2), t(-0.4)]).unwrap();
        let mut expected: Vec<f64> = c.theta.into_iter().chain(c.raw).chain(c.c).map(Float::to_f64).collect();
        for m in c.moves { let m = ricemath_unitary_capi::RmUnitaryChamberMove::from(m); expected.extend([f64::from(m.kind), f64::from(m.a), f64::from(m.b)]); }
        expected.push(f64::from(u32::try_from(c.count).unwrap()));
        check::<T>(22, &[0.3, -0.1, 0.2, -0.4], expected);
    }
    #[test] fn fixed_bits() { fixed::<f64>(); fixed::<f32>(); }
    #[test] fn errors_and_state() {
        args_ptr(1);
        STATE.with_borrow_mut(|s| s.0[0] = f64::NAN);
        assert_eq!(run::<f64>(13), 257);
        let mut detail = empty_detail();
        let mut out = ricemath_unitary_capi::RmUnitaryMat2 { m: [[ricemath_unitary_capi::RmUnitaryComplex { re: 0.0, im: 0.0 }; 2]; 2] };
        // SAFETY: both output pointers refer to live, disjoint, aligned structs.
        assert_eq!(unsafe { ricemath_unitary_capi::rm_unitary_rx(f64::NAN, &mut out, &mut detail) }, 257);
        STATE.with_borrow(|s| { assert_eq!(s.2, detail); assert!(s.1.is_empty()); });
        for (id, args, reason) in [(26, vec![], "unknown function"), (13, vec![0.0; 2], "argument count"), (0, vec![], "part 2")] {
            STATE.with_borrow_mut(|s| { s.0 = args; s.1 = vec![1.0]; });
            assert_eq!(run::<f64>(id), 100);
            STATE.with_borrow(|s| { assert!(s.1.is_empty()); assert_eq!(s.2.code, 100); assert!(s.2.field.iter().all(|b| *b == 0)); assert_eq!(s.2.reason.iter().take(reason.len()).map(|b| b.to_ne_bytes()[0]).collect::<Vec<_>>(), reason.as_bytes()); });
        }
        STATE.with_borrow_mut(|s| s.0 = matrix(gates::canonical_gate(0.5_f64, 0.25, 0.125).unwrap()));
        assert_eq!(run::<f64>(7), 2);
        STATE.with_borrow_mut(|s| s.0 = vec![0.5]);
        assert_eq!(run::<f32>(13), 0);
        STATE.with_borrow(|s| { assert_eq!(s.2, empty_detail()); assert_eq!(s.1.len(), 8); });
    }
    #[test] fn names_and_layout() {
        let text = include_str!("../../tests/fixtures.rs");
        let plan = text.split("const PLAN:").nth(1).unwrap().split("]; ").next().unwrap();
        let names: Vec<_> = plan.split("]; ").next().unwrap().lines().skip(1).take(26).map(|s| s.trim().trim_end_matches(',').trim_matches('"')).collect();
        assert_eq!(FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(), names);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        // SAFETY: the C API returns a static terminated version string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(ricemath_unitary_capi::rm_unitary_version()) }.to_str().unwrap(), ricemath_unitary::VERSION);
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, reason), 80);
        assert_eq!(core::mem::size_of::<RmUnitaryErrorDetail>(), 208);
    }
}
