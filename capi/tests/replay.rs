//! Bitwise fixture replay, error details, and every required null pointer at the C boundary.
#[cfg(test)]
mod common {
    use core::ptr;
    use ricemath_unitary::{self as math, Complex, Error, Float};
    use ricemath_unitary_capi::*;

    trait Image: Sized {
        fn marker() -> Self;
        fn bits(&self) -> Vec<u64>;
        fn values(&self) -> Vec<f64>;
    }
    macro_rules! real {
        ($($t:ty: $marker:expr),+) => { $(impl Image for $t {
            fn marker() -> Self { Self::from_bits($marker) }
            fn bits(&self) -> Vec<u64> { vec![u64::from(self.to_bits())] }
            fn values(&self) -> Vec<f64> { vec![f64::from(*self)] }
        })+ };
    }
    real!(f64: 0x7ff4_dead_beef_0001, f32: 0x7fa0_beef);
    macro_rules! fields {
    ($name:path; $($f:ident),+) => {
        impl<T: Image> Image for $name {
            fn marker() -> Self { Self { $($f: Image::marker(),)+ } }
            fn bits(&self) -> Vec<u64> { [$(self.$f.bits(),)+].concat() }
            fn values(&self) -> Vec<f64> { [$(self.$f.values(),)+].concat() }
        }
    };
}
    fields!(Complex<T>; re, im);
    fields!(RmUnitaryComplex<T>; re, im);
    fields!(RmUnitaryMat2<T>; m);
    fields!(RmUnitaryMat4<T>; m);
    fields!(math::EulerAngles<T>; theta, phi, lambda, phase);
    fields!(RmUnitaryEulerAngles<T>; theta, phi, lambda, phase);
    fields!(math::SymmetricEigen<T>; phases, o);
    fields!(RmUnitarySymmetricEigen<T>; phases, o);
    fields!(math::LocalFactors<T>; phase, a, b);
    fields!(RmUnitaryLocalFactors<T>; phase, a, b);
    fields!(math::KakDecomposition<T>; phase, a0, a1, c, b0, b1);
    fields!(RmUnitaryKakDecomposition<T>; phase, a0, a1, c, b0, b1);
    fields!(math::ChamberReduction<T>; theta, raw, c, moves, count);
    fields!(RmUnitaryChamberReduction<T>; theta, raw, c, moves, count);
    macro_rules! integer {
        ($($t:ty),+) => { $(impl Image for $t {
            fn marker() -> Self { Self::MAX }
            fn bits(&self) -> Vec<u64> { self.to_le_bytes().iter().map(|b| u64::from(*b)).collect() }
            fn values(&self) -> Vec<f64> { vec![f64::from(*self)] }
        })+ };
    }
    integer!(i32, u32);
    macro_rules! take {
        (T, $a:ident) => {{ $a.next().expect("angle") }};
        (M2, $a:ident) => {{ matrix::<_, 2>(&mut $a) }};
        (M4, $a:ident) => {{ matrix::<_, 4>(&mut $a) }};
        (A3, $a:ident) => {{ core::array::from_fn::<_, 3, _>(|_| $a.next().expect("coordinate")) }};
        (A4, $a:ident) => {{ core::array::from_fn::<_, 4, _>(|_| $a.next().expect("phase")) }};
    }
    macro_rules! borrow {
        (M2, $a:ident) => {{ &$a }};
        (M4, $a:ident) => {{ &$a }};
        ($k:ident, $a:ident) => {{ $a }};
    }
    macro_rules! convert {
        (M2, $a:ident) => {{ RmUnitaryMat2::from($a) }};
        (M4, $a:ident) => {{ RmUnitaryMat4::from($a) }};
        ($k:ident, $a:ident) => {{ $a }};
    }
    macro_rules! pass {
        (T, $a:ident, $p:expr, $n:ident) => {{ $a }};
        ($k:ident, $a:ident, $p:expr, $n:ident) => {{ pointer(&$a, $p, $n).cast() }};
    }
    macro_rules! ctype {
    (M2, $t:ty) => { RmUnitaryMat2<$t> }; (M4, $t:ty) => { RmUnitaryMat4<$t> };
    (A3, $t:ty) => { [$t; 3] }; (T, $t:ty) => { $t };
    (C, $t:ty) => { RmUnitaryComplex<$t> }; (E, $t:ty) => { RmUnitaryEulerAngles<$t> };
    (S, $t:ty) => { RmUnitarySymmetricEigen<$t> }; (W, $t:ty) => { RmUnitaryChamberReduction<$t> };
    (K, $t:ty) => { RmUnitaryKakDecomposition<$t> }; (L, $t:ty) => { RmUnitaryLocalFactors<$t> };
}
    macro_rules! row {
    ($t:ty, $r:ident, $nulls:ident, $m:ident::$f:ident, $c:ident, ($($arg:ident:$k:ident:$pos:literal),*) -> $out:ident) => {{
        let mut a = $r.args.iter().copied().map(<$t>::from_f64);
        $(let $arg = take!($k, a);)*
        let result = math::$m::$f($(borrow!($k, $arg)),*);
        emit(&result, $r, <$t>::MANTISSA_DIGITS);
        $(let $arg = convert!($k, $arg);)*
        let names = &[$(stringify!($arg),)* "out"];
        let end = names.len();
        let positions: Vec<_> = [$(($pos, stringify!($k) != "T"),)* (end, true)].into_iter().filter(|(_, p)| *p).map(|(p, _)| p).collect();
        verify(&result, $r.error, names, &positions, $nulls, |out: &mut ctype!($out, $t), n, d| {
            // SAFETY: all arguments are live aligned objects, or the one deliberately null pointer.
            unsafe { $c($(pass!($k, $arg, $pos, n),)* output(out, end, n).cast(), d) }
        })
    }};
    ($t:ty, $r:ident, $nulls:ident, $m:ident::$f:ident, $c:ident, slice $two:tt -> $out:ident) => {{
        let dim = $r.dim;
        let split = (2 * dim * dim).min($r.args.len());
        let (u, v) = $r.args.split_at(split);
        let cm = |a: &[f64]| a.chunks_exact(2).map(|p| Complex::new(<$t>::from_f64(p[0]), <$t>::from_f64(p[1]))).collect::<Vec<_>>();
        let (u, v) = (cm(u), cm(v));
        let result = slice_core!($two, $m::$f, dim, u, v);
        emit(&result, $r, <$t>::MANTISSA_DIGITS);
        let cv = |a: Vec<Complex<$t>>| a.into_iter().map(RmUnitaryComplex::from).collect::<Vec<_>>();
        let (u, v) = (cv(u), cv(v));
        let names = if $two { &["d", "u", "u_len", "v", "v_len", "out"][..] } else { &["d", "u", "u_len", "out"][..] };
        let positions = if $two { &[2, 4, 6][..] } else { &[2, 4][..] };
        verify(&result, $r.error, names, positions, $nulls, |out: &mut ctype!($out, $t), n, d| {
            let up = if n == 2 { ptr::null() } else { u.as_ptr() };
            let vp = if n == 4 { ptr::null() } else { v.as_ptr() };
            slice_c!($two, $c, dim, up, u.len(), vp, v.len(), output(out, names.len(), n), d)
        })
    }};
    ($t:ty, $r:ident, $nulls:ident, $m:ident::$f:ident, $c:ident, special) => {{
        let u = matrix::<$t, 4>(&mut $r.args.iter().copied().map(<$t>::from_f64));
        let result = math::$m::$f(&u);
        emit(&result, $r, <$t>::MANTISSA_DIGITS);
        let u = RmUnitaryMat4::from(u);
        verify(&result, $r.error, &["u", "out_x", "out_g"], &[1, 2, 3], $nulls, |out: &mut (RmUnitaryMat4<$t>, $t), n, d| {
            // SAFETY: valid disjoint objects, except the deliberately null argument.
            unsafe { $c(pointer(&u, 1, n), output(&mut out.0, 2, n), output(&mut out.1, 3, n), d) }
        })
    }};
}
    macro_rules! slice_core {
        (true, $m:ident::$f:ident, $d:ident, $u:ident, $v:ident) => {
            math::$m::$f($d, &$u, &$v)
        };
        (false, $m:ident::$f:ident, $d:ident, $u:ident, $v:ident) => {
            math::$m::$f($d, &$u)
        };
    }
    macro_rules! slice_c {
    (true, $f:ident, $d:expr, $u:expr, $ul:expr, $v:expr, $vl:expr, $o:expr, $e:expr) => {{
        // SAFETY: slices are live (including non-null empty Vec pointers), outputs disjoint; one pointer may be null.
        unsafe { $f($d, $u, $ul, $v, $vl, $o, $e) }
    }};
    (false, $f:ident, $d:expr, $u:expr, $ul:expr, $v:expr, $vl:expr, $o:expr, $e:expr) => {{
        let _ = $v;
        // SAFETY: live slice and disjoint outputs, or one deliberately null pointer.
        unsafe { $f($d, $u, $ul, $o, $e) }
    }};
}
    macro_rules! choose {
    (wide, $t:ty, $r:ident, $n:ident, $m:ident::$f:ident, ($c:ident, $c32:ident), $($rest:tt)*) => {{ fn check($r: &Row<'_>, $n: bool) -> bool { row!($t, $r, $n, $m::$f, $c, $($rest)*) } check(&$r, $n) }};
    (narrow, $t:ty, $r:ident, $n:ident, $m:ident::$f:ident, ($c:ident, $c32:ident), $($rest:tt)*) => {{ fn check($r: &Row<'_>, $n: bool) -> bool { row!($t, $r, $n, $m::$f, $c32, $($rest)*) } check(&$r, $n) }};
}
    macro_rules! table {
    ($t:ty, $r:ident, $n:ident, $which:ident) => { match $r.function {
        "rx" => choose!($which, $t, $r, $n, gates::rx, (rm_unitary_rx, rm_unitary_rx_f32), (theta:T:1) -> M2),
        "ry" => choose!($which, $t, $r, $n, gates::ry, (rm_unitary_ry, rm_unitary_ry_f32), (theta:T:1) -> M2),
        "rz" => choose!($which, $t, $r, $n, gates::rz, (rm_unitary_rz, rm_unitary_rz_f32), (theta:T:1) -> M2),
        "u3" => choose!($which, $t, $r, $n, gates::u3, (rm_unitary_u3, rm_unitary_u3_f32), (theta:T:1, phi:T:2, lambda:T:3) -> M2),
        "canonical_gate" => choose!($which, $t, $r, $n, gates::canonical_gate, (rm_unitary_canonical_gate, rm_unitary_canonical_gate_f32), (a:T:1, b:T:2, c:T:3) -> M4),
        "kron" => choose!($which, $t, $r, $n, gates::kron, (rm_unitary_kron, rm_unitary_kron_f32), (a:M2:1, b:M2:2) -> M4),
        "zyz_angles" => choose!($which, $t, $r, $n, euler_zyz::zyz_angles, (rm_unitary_zyz_angles, rm_unitary_zyz_angles_f32), (u:M2:1) -> E),
        "u3_angles" => choose!($which, $t, $r, $n, euler_zyz::u3_angles, (rm_unitary_u3_angles, rm_unitary_u3_angles_f32), (u:M2:1) -> E),
        "zxz_angles" => choose!($which, $t, $r, $n, euler_zxz::zxz_angles, (rm_unitary_zxz_angles, rm_unitary_zxz_angles_f32), (u:M2:1) -> E),
        "magic_basis" => choose!($which, $t, $r, $n, special::magic_basis, (rm_unitary_magic_basis, rm_unitary_magic_basis_f32), (u:M4:1) -> M4),
        "from_magic_basis" => choose!($which, $t, $r, $n, special::from_magic_basis, (rm_unitary_from_magic_basis, rm_unitary_from_magic_basis_f32), (y:M4:1) -> M4),
        "symmetric_unitary_eigen" => choose!($which, $t, $r, $n, symunitary::symmetric_unitary_eigen, (rm_unitary_symmetric_unitary_eigen, rm_unitary_symmetric_unitary_eigen_f32), (m:M4:1) -> S),
        "weyl_chamber" => choose!($which, $t, $r, $n, chamber::weyl_chamber, (rm_unitary_weyl_chamber, rm_unitary_weyl_chamber_f32), (phases:A4:1) -> W),
        "weyl_coordinates" => choose!($which, $t, $r, $n, weyl::weyl_coordinates, (rm_unitary_weyl_coordinates, rm_unitary_weyl_coordinates_f32), (u:M4:1) -> A3),
        "makhlin_invariants" => choose!($which, $t, $r, $n, invariants::makhlin_invariants, (rm_unitary_makhlin_invariants, rm_unitary_makhlin_invariants_f32), (u:M4:1) -> A3),
        "makhlin_from_weyl" => choose!($which, $t, $r, $n, invariants::makhlin_from_weyl, (rm_unitary_makhlin_from_weyl, rm_unitary_makhlin_from_weyl_f32), (c:A3:1) -> A3),
        "kak_decompose" => choose!($which, $t, $r, $n, kak::kak_decompose, (rm_unitary_kak_decompose, rm_unitary_kak_decompose_f32), (u:M4:1) -> K),
        "kron_factor" => choose!($which, $t, $r, $n, local::kron_factor, (rm_unitary_kron_factor, rm_unitary_kron_factor_f32), (u:M4:1) -> L),
        "special_unitary" => choose!($which, $t, $r, $n, special::special_unitary, (rm_unitary_special_unitary, rm_unitary_special_unitary_f32), special),
        "unitarity_defect" => choose!($which, $t, $r, $n, overlap::unitarity_defect, (rm_unitary_unitarity_defect, rm_unitary_unitarity_defect_f32), slice false -> T),
        "trace_overlap" => choose!($which, $t, $r, $n, overlap::trace_overlap, (rm_unitary_trace_overlap, rm_unitary_trace_overlap_f32), slice true -> C),
        "process_fidelity" => choose!($which, $t, $r, $n, fidelity::process_fidelity, (rm_unitary_process_fidelity, rm_unitary_process_fidelity_f32), slice true -> T),
        "average_gate_fidelity" => choose!($which, $t, $r, $n, fidelity::average_gate_fidelity, (rm_unitary_average_gate_fidelity, rm_unitary_average_gate_fidelity_f32), slice true -> T),
        "average_gate_infidelity" => choose!($which, $t, $r, $n, fidelity::average_gate_infidelity, (rm_unitary_average_gate_infidelity, rm_unitary_average_gate_infidelity_f32), slice true -> T),
        "frobenius_distance" => choose!($which, $t, $r, $n, distance::frobenius_distance, (rm_unitary_frobenius_distance, rm_unitary_frobenius_distance_f32), slice true -> T),
        "phase_invariant_distance" => choose!($which, $t, $r, $n, distance::phase_invariant_distance, (rm_unitary_phase_invariant_distance, rm_unitary_phase_invariant_distance_f32), slice true -> T),
        _ => false,
    }};
}

    // The two generated tests share the row parser and all field-level checks.
    macro_rules! checks {
        ($($test:ident: $nulls:literal),+) => {
            impl<T: Image, const N: usize> Image for [T; N] {
                fn marker() -> Self { core::array::from_fn(|_| T::marker()) }
                fn bits(&self) -> Vec<u64> { self.iter().flat_map(Image::bits).collect() }
                fn values(&self) -> Vec<f64> { self.iter().flat_map(Image::values).collect() }
            }
            impl Image for usize {
                fn marker() -> Self { 0 }
                fn bits(&self) -> Vec<u64> { u32::try_from(*self).expect("count").bits() }
                fn values(&self) -> Vec<f64> { u32::try_from(*self).expect("count").values() }
            }
            impl Image for RmUnitaryChamberMove {
                fn marker() -> Self { Self { kind: -1, a: -1, b: -1 } }
                fn bits(&self) -> Vec<u64> { [self.kind.bits(), self.a.bits(), self.b.bits()].concat() }
                fn values(&self) -> Vec<f64> { [self.kind.values(), self.a.values(), self.b.values()].concat() }
            }
            impl Image for math::ChamberMove {
                fn marker() -> Self { Self::None }
                fn bits(&self) -> Vec<u64> {
                    let v = RmUnitaryChamberMove::from(*self); v.bits()
                }
                fn values(&self) -> Vec<f64> {
                    let idx = |i| i32::try_from(i).expect("coordinate");
                    let (kind, a, b) = match *self {
                        Self::None => (0, 0, 0), Self::Shift { axis, k } => (1, idx(axis), k),
                        Self::Swap { i, j } => (2, idx(i), idx(j)), Self::Flip { i, j } => (3, idx(i), idx(j)),
                    };
                    [kind.values(), a.values(), b.values()].concat()
                }
            }
            impl<A: Image, B: Image> Image for (A, B) {
                fn marker() -> Self { (A::marker(), B::marker()) }
                fn bits(&self) -> Vec<u64> { [self.0.bits(), self.1.bits()].concat() }
                fn values(&self) -> Vec<f64> { [self.0.values(), self.1.values()].concat() }
            }
            fn detail(dirty: bool) -> RmUnitaryErrorDetail {
                let v = u64::from(dirty);
                RmUnitaryErrorDetail { code: i32::from(dirty), set: u32::from(dirty), expected: v, found: v, index: v,
                    expected_value: if dirty { 7.0 } else { 0.0 }, found_value: if dirty { 8.0 } else { 0.0 },
                    field: [core::ffi::c_char::from(dirty); 32], reason: [core::ffi::c_char::from(dirty); 128] }
            }
            fn same(a: &RmUnitaryErrorDetail, b: &RmUnitaryErrorDetail) -> bool {
                a == b && a.expected_value.to_bits() == b.expected_value.to_bits()
                    && a.found_value.to_bits() == b.found_value.to_bits()
            }
            fn pointer<T>(v: &T, pos: usize, null: usize) -> *const T {
                if pos == null { ptr::null() } else { ptr::from_ref(v) }
            }
            fn output<T>(v: &mut T, pos: usize, null: usize) -> *mut T {
                if pos == null { ptr::null_mut() } else { ptr::from_mut(v) }
            }
            fn verify<R: Image, O: Image>(result: &Result<R, Error>, error: &str, names: &[&str],
                positions: &[usize], nulls: bool,
                mut call: impl FnMut(&mut O, usize, *mut RmUnitaryErrorDetail) -> i32) -> bool {
                let mut ok = true;
                let mut run = |null, optional| {
                    let mut out = O::marker(); let before = out.bits(); let mut d = detail(true);
                    let code = call(&mut out, null, if optional { ptr::null_mut() } else { &raw mut d });
                    let (want, bits, expected) = if null != 0 {
                        let code = 3 + 256 * i32::try_from(null).expect("argument position");
                        let mut expected = detail(false); expected.code = code;
                        for (to, byte) in expected.field.iter_mut().zip(names[null - 1].bytes()) {
                            *to = core::ffi::c_char::from_ne_bytes([byte]);
                        }
                        for (to, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
                            *to = core::ffi::c_char::from_ne_bytes([*byte]);
                        }
                        (code, before, expected)
                    } else { match result {
                        Ok(value) => { ok &= error == "-"; (0, value.bits(), detail(false)) }
                        Err(e) => {
                            let code = error_code(e, names);
                            ok &= if error == "NoValue" { code == 2 } else {
                                error.strip_prefix("InvalidInput:").is_some_and(|field| code & 255 == 1 &&
                                    names.iter().position(|n| *n == field).is_some_and(|p| {
                                        usize::try_from(code >> 8).ok() == Some(p + 1)
                                    }))
                            };
                            (code, before, fault_of(e, names).detail())
                        }
                    }};
                    ok &= code == want && out.bits() == bits && (optional || same(&d, &expected));
                };
                if nulls { for pos in positions { run(*pos, false); } }
                else { run(0, false); if result.is_err() { run(0, true); } }
                ok
            }
            fn matrix<T: Float, const N: usize>(a: &mut impl Iterator<Item = T>) -> [[Complex<T>; N]; N] {
                core::array::from_fn(|_| core::array::from_fn(|_| {
                    Complex::new(a.next().expect("real"), a.next().expect("imaginary"))
                }))
            }
            struct Row<'a> { function: &'a str, case: &'a str, error: &'a str, dim: usize, args: Vec<f64>, oracle: Vec<f64>, bound: f64 }
            fn rows(text: &str) -> Vec<(usize, Row<'_>)> {
                let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().expect("header").1.split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).expect("column");
                lines.map(|(i, line)| {
                    let fields: Vec<_> = line.split('\t').collect(); let ints = fields[col("ints")];
                    (i + 1, Row { function: fields[col("function")], case: fields[col("case")],
                        error: fields[col("error")], dim: if ints == "-" { 0 } else { ints.parse().expect("dimension") },
                        args: fields[col("args")].split(';').filter(|s| *s != "-")
                            .map(|s| s.parse::<f64>().expect("number")).collect(), oracle: Vec::new(), bound: 0.0 })
                }).collect()
            }
            fn replay(nulls: bool) {
                let mut failures = Vec::new();
                for (file, text, wide) in [
                    ("values.tsv", include_str!("../../tests/fixtures/values.tsv"), true),
                    ("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), false)] {
                    let rows = rows(text); let errors = rows.iter().filter(|(_, r)| r.error != "-").count();
                    assert_eq!((rows.len(), errors), (369, 70));
                    let mut seen = std::collections::BTreeSet::new();
                    for (line, r) in rows {
                        if nulls && (r.error != "-" || !seen.insert(r.function)) { continue; }
                        seen.insert(r.function);
                        let ok = if wide { table!(f64, r, nulls, wide) } else { table!(f32, r, nulls, narrow) };
                        if !ok { failures.push(format!("{file}:{line} {} {}", r.function, r.case)); }
                    }
                    assert_eq!(seen.len(), 26);
                    println!("{file}: 369 replayed rows, {errors} error rows; 26 functions (nulls={nulls})");
                }
                assert!(failures.is_empty(), "{} differences:\n{}", failures.len(),
                    failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            }
            $(#[test] fn $test() { replay($nulls); })+
        };
    }
    checks!(all_rows_match_core: false, every_required_pointer_rejects_null: true);

    // Analytic expectations below use scalar identities, not the crate's gate constructors.
    fn diagonal(n: usize, x: f64) -> Vec<f64> {
        (0..n * n)
            .flat_map(|j| [if j / n == j % n { x } else { 0.0 }, 0.0])
            .collect()
    }

    fn observe(name: &str, raw: &[f64]) -> Vec<f64> {
        match name {
            "symmetric_unitary_eigen" => raw[..4].to_vec(),
            "weyl_chamber" => raw[7..10].to_vec(),
            "kak_decompose" => raw[17..20].to_vec(),
            "kron_factor" => [1, 3, 9, 11].map(|j| raw[j].hypot(raw[j + 1])).to_vec(),
            _ => raw.to_vec(),
        }
    }

    fn emit<R: Image>(result: &Result<R, Error>, row: &Row<'_>, digits: u32) {
        if row.case != "binding_fresh" {
            return;
        }
        let raw = result.as_ref().expect("fresh value").values();
        let observed = observe(row.function, &raw);
        assert_eq!(observed.len(), row.oracle.len(), "{} shape", row.function);
        for (a, o) in observed.iter().zip(&row.oracle) {
            assert!(
                (a - o).abs() <= row.bound,
                "{}: {a} vs {o}, bound {}",
                row.function,
                row.bound
            );
        }
        let list = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{x:.17e}"))
                .collect::<Vec<_>>()
                .join(";")
        };
        println!(
            "F\t{}\t{}\t{}\t{}\t{}\t{:.17e}\t{}",
            if digits == 24 { "f32" } else { "f64" },
            row.function,
            row.dim,
            list(&row.args),
            list(&row.oracle),
            row.bound,
            list(&raw)
        );
    }

    /// Given completed original bindings, when ten distinct analytic inputs run, then
    /// Rust meets the original fixture bound and C matches every Rust result bit/detail.
    #[test]
    fn binding_fresh_points() {
        use std::collections::{BTreeMap, BTreeSet};
        for (text, wide) in [
            (include_str!("../../tests/fixtures/values.tsv"), true),
            (include_str!("../../tests/fixtures/values_f32.tsv"), false),
        ] {
            let original = rows(text);
            let header: Vec<_> = text
                .lines()
                .find(|l| !l.starts_with('#'))
                .expect("header")
                .split('\t')
                .collect();
            let kcol = header.iter().position(|s| *s == "k").expect("k");
            let mut bounds: BTreeMap<&str, f64> = BTreeMap::new();
            for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let f: Vec<_> = line.split('\t').collect();
                if let Ok(k) = f[kcol].parse::<f64>() {
                    bounds
                        .entry(f[0])
                        .and_modify(|v| *v = v.min(k))
                        .or_insert(k);
                }
            }
            let names: BTreeSet<_> = original.iter().map(|(_, r)| r.function).collect();
            assert_eq!(names.len(), 26);
            for name in names {
                let mut seen = BTreeSet::new();
                for i in 1..=10_u32 {
                    let t = f64::from(i + 20) / 128.0;
                    let s = 1.0 + f64::from(i) / 65536.0;
                    let mut dim = 0;
                    let mut args = Vec::new();
                    let oracle = match name {
                        "rx" | "ry" | "rz" | "u3" => args_gate(name, t, &mut args),
                        "canonical_gate" => {
                            args = vec![t, 0.0, 0.0];
                            let mut m = diagonal(4, t.cos());
                            for j in 0..4 {
                                m[2 * (4 * j + 3 - j) + 1] = t.sin();
                            }
                            m
                        }
                        "makhlin_from_weyl" => {
                            args = vec![t, 0.0, 0.0];
                            let c = (2.0 * t).cos();
                            vec![c * c, 0.0, 2.0 * c * c + 1.0]
                        }
                        "weyl_chamber" => {
                            args = vec![t, t, -t, -t];
                            vec![t / 2.0, 0.0, 0.0]
                        }
                        "kron" => {
                            args = [diagonal(2, s), diagonal(2, 1.0)].concat();
                            diagonal(4, s)
                        }
                        "zyz_angles" | "zxz_angles" | "u3_angles" => {
                            args = diagonal(2, s);
                            vec![0.0; 4]
                        }
                        "magic_basis" | "from_magic_basis" => {
                            args = diagonal(4, s);
                            diagonal(4, s)
                        }
                        "special_unitary" => {
                            args = diagonal(4, s);
                            [diagonal(4, 1.0), vec![0.0]].concat()
                        }
                        "symmetric_unitary_eigen" => {
                            args = diagonal(4, s);
                            vec![0.0; 4]
                        }
                        "weyl_coordinates" | "kak_decompose" => {
                            args = diagonal(4, s);
                            vec![0.0; 3]
                        }
                        "makhlin_invariants" => {
                            args = diagonal(4, s);
                            vec![1.0, 0.0, 3.0]
                        }
                        "kron_factor" => {
                            args = diagonal(4, s);
                            vec![1.0, 0.0, 1.0, 0.0]
                        }
                        _ => {
                            dim = usize::try_from(i + 2).expect("dimension");
                            let d = f64::from(i + 2);
                            args = diagonal(dim, 1.0);
                            if name != "unitarity_defect" {
                                args.extend((0..dim * dim).flat_map(|j| {
                                    [
                                        if j % dim == (j / dim + 1) % dim {
                                            1.0
                                        } else {
                                            0.0
                                        },
                                        0.0,
                                    ]
                                }));
                            }
                            match name {
                                "unitarity_defect" => vec![0.0],
                                "trace_overlap" => vec![0.0, 0.0],
                                "process_fidelity" => vec![0.0],
                                "average_gate_fidelity" => vec![1.0 / (d + 1.0)],
                                "average_gate_infidelity" => vec![d / (d + 1.0)],
                                "frobenius_distance" | "phase_invariant_distance" => {
                                    vec![(2.0 * d).sqrt()]
                                }
                                _ => panic!("unknown binding function {name}"),
                            }
                        }
                    };
                    // Exact dyadic input values survive rounding to either supported type.
                    let key = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                    assert!(seen.insert((dim, key(&args))), "duplicate fresh input");
                    assert!(
                        !original.iter().any(|(_, r)| r.function == name
                            && r.dim == dim
                            && key(&r.args) == key(&args)),
                        "original input repeated: {name}"
                    );
                    let scale = if name == "average_gate_infidelity" {
                        oracle[0].abs().max(f64::EPSILON)
                    } else {
                        args.iter()
                            .chain(&oracle)
                            .fold(1.0_f64, |a, b| a.max(b.abs()))
                    };
                    let eps = if wide {
                        f64::EPSILON
                    } else {
                        f64::from(f32::EPSILON)
                    };
                    let r = Row {
                        function: name,
                        case: "binding_fresh",
                        error: "-",
                        dim,
                        args,
                        oracle,
                        bound: bounds[name] * eps * scale,
                    };
                    let nulls = false;
                    assert!(
                        if wide {
                            table!(f64, r, nulls, wide)
                        } else {
                            table!(f32, r, nulls, narrow)
                        },
                        "{name} C/Rust agreement"
                    );
                }
                assert_eq!(seen.len(), 10);
            }
        }
    }

    fn args_gate(name: &str, t: f64, args: &mut Vec<f64>) -> Vec<f64> {
        *args = if name == "u3" {
            vec![t, 0.0, 0.0]
        } else {
            vec![t]
        };
        let (c, s) = ((t / 2.0).cos(), (t / 2.0).sin());
        match name {
            "rx" => vec![c, 0.0, 0.0, -s, 0.0, -s, c, 0.0],
            "ry" | "u3" => vec![c, 0.0, -s, 0.0, s, 0.0, c, 0.0],
            _ => vec![c, -s, 0.0, 0.0, 0.0, 0.0, c, s],
        }
    }
}
