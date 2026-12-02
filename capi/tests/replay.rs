//! Bitwise fixture replay, error details, and every required null pointer at the C boundary.
use core::ptr;
use ricemath_unitary::{self as math, Complex, Error, Float};
use ricemath_unitary_capi::*;

trait Image: Sized {
    fn marker() -> Self;
    fn bits(&self) -> Vec<u64>;
}
macro_rules! real {
    ($t:ty, $marker:expr) => {
        impl Image for $t {
            fn marker() -> Self { Self::from_bits($marker) }
            fn bits(&self) -> Vec<u64> { vec![u64::from(self.to_bits())] }
        }
    };
}
real!(f64, 0x7ff4_dead_beef_0001);
real!(f32, 0x7fa0_beef);
impl<T: Image, const N: usize> Image for [T; N] {
    fn marker() -> Self { core::array::from_fn(|_| T::marker()) }
    fn bits(&self) -> Vec<u64> { self.iter().flat_map(Image::bits).collect() }
}
macro_rules! fields {
    ($name:path; $($f:ident),+) => {
        impl<T: Image> Image for $name {
            fn marker() -> Self { Self { $($f: Image::marker(),)+ } }
            fn bits(&self) -> Vec<u64> { [$(self.$f.bits(),)+].concat() }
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
    ($t:ty) => { impl Image for $t {
        fn marker() -> Self { Self::MAX }
        fn bits(&self) -> Vec<u64> { self.to_le_bytes().iter().map(|b| u64::from(*b)).collect() }
    } };
}
integer!(i32);
integer!(u32);
impl Image for RmUnitaryChamberMove {
    fn marker() -> Self { Self { kind: -1, a: -1, b: -1 } }
    fn bits(&self) -> Vec<u64> { [self.kind.bits(), self.a.bits(), self.b.bits()].concat() }
}
impl Image for math::ChamberMove {
    fn marker() -> Self { Self::None }
    fn bits(&self) -> Vec<u64> {
        let idx = |i| i32::try_from(i).expect("coordinate");
        let (kind, a, b) = match *self {
            Self::None => (0, 0, 0), Self::Shift { axis, k } => (1, idx(axis), k),
            Self::Swap { i, j } => (2, idx(i), idx(j)), Self::Flip { i, j } => (3, idx(i), idx(j)),
        };
        [kind.bits(), a.bits(), b.bits()].concat()
    }
}
impl<A: Image, B: Image> Image for (A, B) {
    fn marker() -> Self { (A::marker(), B::marker()) }
    fn bits(&self) -> Vec<u64> { [self.0.bits(), self.1.bits()].concat() }
}
fn detail(dirty: bool) -> RmUnitaryErrorDetail {
    let v = u64::from(dirty);
    RmUnitaryErrorDetail { code: i32::from(dirty), set: u32::from(dirty), expected: v,
        found: v, index: v, expected_value: if dirty { 7.0 } else { 0.0 },
        found_value: if dirty { 8.0 } else { 0.0 }, field: [i8::from(dirty); 32], reason: [i8::from(dirty); 128] }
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
fn verify<R: Image, O: Image>(core: Result<R, Error>, error: &str, names: &[&str], positions: &[usize], nulls: bool,
    mut call: impl FnMut(&mut O, usize, *mut RmUnitaryErrorDetail) -> i32) -> bool {
    let mut ok = true;
    let mut run = |null, optional| {
        let mut out = O::marker();
        let before = out.bits();
        let mut d = detail(true);
        let code = call(&mut out, null, if optional { ptr::null_mut() } else { &mut d });
        let (want, bits, expected) = if null != 0 {
            let code = 3 + 256 * i32::try_from(null).expect("argument position");
            let mut expected = detail(false);
            expected.code = code;
            for (to, byte) in expected.field.iter_mut().zip(names[null - 1].bytes()) { *to = core::ffi::c_char::from_ne_bytes([byte]); }
            for (to, byte) in expected.reason.iter_mut().zip(b"the pointer is null") { *to = core::ffi::c_char::from_ne_bytes([*byte]); }
            (code, before, expected)
        } else { match &core {
            Ok(value) => { ok &= error == "-"; (0, value.bits(), detail(false)) }
            Err(e) => {
                let code = error_code(e, names);
                ok &= if error == "NoValue" { code == 2 } else {
                    error.strip_prefix("InvalidInput:").is_some_and(|field| code & 255 == 1
                        && names.iter().position(|n| *n == field).is_some_and(|p| usize::try_from(code >> 8).ok() == Some(p + 1)))
                };
                (code, before, fault_of(e, names).detail())
            }
        }};
        ok &= code == want && out.bits() == bits && (optional || same(&d, &expected));
    };
    if nulls { for pos in positions { run(*pos, false); } }
    else { run(0, false); if core.is_err() { run(0, true); } }
    ok
}
fn matrix<T: Float, const N: usize>(a: &mut impl Iterator<Item = T>) -> [[Complex<T>; N]; N] {
    core::array::from_fn(|_| core::array::from_fn(|_| Complex::new(a.next().expect("real"), a.next().expect("imaginary"))))
}
macro_rules! take {
    (T, $a:ident) => { $a.next().expect("angle") };
    (M2, $a:ident) => { matrix::<_, 2>(&mut $a) };
    (M4, $a:ident) => { matrix::<_, 4>(&mut $a) };
    (A3, $a:ident) => { core::array::from_fn::<_, 3, _>(|_| $a.next().expect("coordinate")) };
    (A4, $a:ident) => { core::array::from_fn::<_, 4, _>(|_| $a.next().expect("phase")) };
}
macro_rules! borrow {
    (M2, $a:ident) => { &$a }; (M4, $a:ident) => { &$a }; ($k:ident, $a:ident) => { $a };
}
macro_rules! convert {
    (M2, $a:ident) => { RmUnitaryMat2::from($a) }; (M4, $a:ident) => { RmUnitaryMat4::from($a) }; ($k:ident, $a:ident) => { $a };
}
macro_rules! pass {
    (T, $a:ident, $p:expr, $n:ident) => { $a };
    ($k:ident, $a:ident, $p:expr, $n:ident) => { pointer(&$a, $p, $n).cast() };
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
        $(let $arg = convert!($k, $arg);)*
        let names = &[$(stringify!($arg),)* "out"];
        let end = names.len();
        let positions: Vec<_> = names.iter().enumerate().filter_map(|(p, _)| {
            let scalar = false $(|| (p + 1 == $pos && stringify!($k) == "T"))*;
            (!scalar).then_some(p + 1)
        }).collect();
        verify(result, $r.error, names, &positions, $nulls, |out: &mut ctype!($out, $t), n, d| {
            // SAFETY: all arguments are live aligned objects, or the one deliberately null pointer.
            unsafe { $c($(pass!($k, $arg, $pos, n),)* output(out, end, n).cast(), d) }
        })
    }};
    ($t:ty, $r:ident, $nulls:ident, $m:ident::$f:ident, $c:ident, slice $two:literal -> $out:ident) => {{
        let dim = $r.dim;
        let split = (2 * dim * dim).min($r.args.len());
        let (u, v) = $r.args.split_at(split);
        let cm = |a: &[f64]| a.chunks_exact(2).map(|p| Complex::new(<$t>::from_f64(p[0]), <$t>::from_f64(p[1]))).collect::<Vec<_>>();
        let (u, v) = (cm(u), cm(v));
        let result = slice_core!($two, $m::$f, dim, u, v);
        let cv = |a: Vec<Complex<$t>>| a.into_iter().map(RmUnitaryComplex::from).collect::<Vec<_>>();
        let (u, v) = (cv(u), cv(v));
        let names = if $two { &["d", "u", "u_len", "v", "v_len", "out"][..] } else { &["d", "u", "u_len", "out"][..] };
        let positions = if $two { &[2, 4, 6][..] } else { &[2, 4][..] };
        verify(result, $r.error, names, positions, $nulls, |out: &mut ctype!($out, $t), n, d| {
            let up = if n == 2 { ptr::null() } else { u.as_ptr() };
            let vp = if n == 4 { ptr::null() } else { v.as_ptr() };
            slice_c!($two, $c, dim, up, u.len(), vp, v.len(), output(out, names.len(), n), d)
        })
    }};
    ($t:ty, $r:ident, $nulls:ident, $m:ident::$f:ident, $c:ident, special) => {{
        let u = matrix::<$t, 4>(&mut $r.args.iter().copied().map(<$t>::from_f64));
        let result = math::$m::$f(&u);
        let u = RmUnitaryMat4::from(u);
        verify(result, $r.error, &["u", "out_x", "out_g"], &[1, 2, 3], $nulls, |out: &mut (RmUnitaryMat4<$t>, $t), n, d| {
            // SAFETY: valid disjoint objects, except the deliberately null argument.
            unsafe { $c(pointer(&u, 1, n), output(&mut out.0, 2, n), output(&mut out.1, 3, n), d) }
        })
    }};
}
macro_rules! slice_core {
    (true, $m:ident::$f:ident, $d:ident, $u:ident, $v:ident) => { math::$m::$f($d, &$u, &$v) };
    (false, $m:ident::$f:ident, $d:ident, $u:ident, $v:ident) => { math::$m::$f($d, &$u) };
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
    (wide, $t:ty, $r:ident, $n:ident, $m:ident::$f:ident, ($c:ident, $c32:ident), $($rest:tt)*) => { row!($t, $r, $n, $m::$f, $c, $($rest)*) };
    (narrow, $t:ty, $r:ident, $n:ident, $m:ident::$f:ident, ($c:ident, $c32:ident), $($rest:tt)*) => { row!($t, $r, $n, $m::$f, $c32, $($rest)*) };
}
struct Row<'a> { function: &'a str, case: &'a str, error: &'a str, dim: usize, args: Vec<f64> }
fn rows(text: &str) -> Vec<(usize, Row<'_>)> {
    let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().expect("header").1.split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).expect("column");
    lines.map(|(i, line)| {
        let fields: Vec<_> = line.split('\t').collect();
        let ints = fields[col("ints")];
        (i + 1, Row { function: fields[col("function")], case: fields[col("case")], error: fields[col("error")],
            dim: if ints == "-" { 0 } else { ints.parse().expect("dimension") },
            args: fields[col("args")].split(';').filter(|s| *s != "-").map(|s| s.parse().expect("number")).collect() })
    }).collect()
}
fn replay(nulls: bool) {
    let mut failures = Vec::new();
    for (file, text, wide) in [("values.tsv", include_str!("../../tests/fixtures/values.tsv"), true),
        ("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), false)] {
        let rows = rows(text);
        let errors = rows.iter().filter(|(_, r)| r.error != "-").count();
        assert_eq!((rows.len(), errors), (369, 70));
        let mut seen = std::collections::BTreeSet::new();
        for (line, r) in rows {
            if nulls && (r.error != "-" || !seen.insert(r.function)) { continue; }
            seen.insert(r.function);
            let ok = if wide { table!(f64, r, nulls, wide) } else { table!(f32, r, nulls, narrow) };
            if !ok { failures.push(format!("{file}:{} {} {}", line, r.function, r.case)); }
        }
        assert_eq!(seen.len(), 26);
        println!("{file}: 369 replayed rows, {errors} error rows; 26 functions (nulls={nulls})");
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
#[test]
fn all_rows_match_core() { replay(false); }
#[test]
fn every_required_pointer_rejects_null() { replay(true); }
