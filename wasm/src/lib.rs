//! Plain C ABI for WebAssembly: one instance is for one thread.
//! A Rust panic is a trap; the module allocates its argument and result lists.
use core::ffi::{CStr, c_char};
use ricemath_unitary::{Complex, Float};
use ricemath_unitary_capi::RmUnitaryErrorDetail;
use std::cell::RefCell;

/// Numbered functions, in fixture PLAN order.
pub const FUNCTION_NAMES: [&CStr; 26] = [
    c"average_gate_fidelity",
    c"average_gate_infidelity",
    c"canonical_gate",
    c"frobenius_distance",
    c"from_magic_basis",
    c"kak_decompose",
    c"kron",
    c"kron_factor",
    c"magic_basis",
    c"makhlin_from_weyl",
    c"makhlin_invariants",
    c"phase_invariant_distance",
    c"process_fidelity",
    c"rx",
    c"ry",
    c"rz",
    c"special_unitary",
    c"symmetric_unitary_eigen",
    c"trace_overlap",
    c"u3",
    c"u3_angles",
    c"unitarity_defect",
    c"weyl_chamber",
    c"weyl_coordinates",
    c"zxz_angles",
    c"zyz_angles",
];
/// Invalid function number, argument count, or a function reserved for part 2.
pub const RM_UNITARY_WASM_BAD_CALL: i32 = 100;
/// Failure before or during a core call.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call with a static explanation.
    BadCall(&'static str),
    /// Core error and the C argument names, including outputs.
    Core(ricemath_unitary::Error, &'static [&'static str]),
}
fn read_matrix<T: Float, const N: usize>(a: &mut impl Iterator<Item = T>) -> [[Complex<T>; N]; N] {
    core::array::from_fn(|_| core::array::from_fn(|_| Complex::new(next(a), next(a))))
}
fn next<T: Float>(a: &mut impl Iterator<Item = T>) -> T {
    a.next().unwrap_or(T::ZERO)
}
fn values<T: Float>(out: &mut Vec<f64>, v: impl IntoIterator<Item = T>) {
    out.extend(v.into_iter().map(Float::to_f64));
}
fn matrix<T: Float, const N: usize>(out: &mut Vec<f64>, m: [[Complex<T>; N]; N]) {
    for z in m.into_iter().flatten() {
        values(out, [z.re, z.im]);
    }
}
macro_rules! pack {
    (mat, $o:ident, $v:ident) => {
        matrix($o, $v)
    };
    (vals, $o:ident, $v:ident) => {
        values($o, $v)
    };
    (euler, $o:ident, $v:ident) => {
        values($o, [$v.theta, $v.phi, $v.lambda, $v.phase])
    };
    (special, $o:ident, $v:ident) => {{
        matrix($o, $v.0);
        values($o, [$v.1]);
    }};
    (eigen, $o:ident, $v:ident) => {{
        values($o, $v.phases);
        values($o, $v.o.into_iter().flatten());
    }};
    (local, $o:ident, $v:ident) => {{
        values($o, [$v.phase]);
        matrix($o, $v.a);
        matrix($o, $v.b);
    }};
    (kak, $o:ident, $v:ident) => {{
        values($o, [$v.phase]);
        matrix($o, $v.a0);
        matrix($o, $v.a1);
        values($o, $v.c);
        matrix($o, $v.b0);
        matrix($o, $v.b1);
    }};
    (chamber, $o:ident, $v:ident) => {{
        values($o, $v.theta);
        values($o, $v.raw);
        values($o, $v.c);
        for m in $v.moves {
            let m = ricemath_unitary_capi::RmUnitaryChamberMove::from(m);
            $o.extend([f64::from(m.kind), f64::from(m.a), f64::from(m.b)]);
        }
        $o.push(f64::from(u32::try_from($v.count).unwrap_or(u32::MAX)));
    }};
}
macro_rules! dispatch {
    ($($id:literal: $module:ident::$f:ident ($($name:literal: $arg:ident),*) [$count:literal] => $kind:ident;)*) => {
        /// Call a numbered function with flat f64 arguments, rounded to T first.
        /// # Errors
        /// Returns a bad call for invalid shape/number, or the unchanged core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            match function {
                $($id => {
                    if args.len() != $count { return Err(Fault::BadCall("argument count")); }
                    let mut a = args.iter().copied().map(T::from_f64);
                    let v = ricemath_unitary::$module::$f($(input!($arg, a)),*)
                        .map_err(|e| Fault::Core(e, &[$($name,)* "out"]))?;
                    pack!($kind, out, v);
                },)*
                0 | 1 | 3 | 11 | 12 | 18 | 21 => return Err(Fault::BadCall("part 2")),
                _ => return Err(Fault::BadCall("unknown function")),
            }
            Ok(())
        }
    };
}
macro_rules! input {
    (scalar, $a:ident) => {
        next(&mut $a)
    };
    (mat2, $a:ident) => {
        &read_matrix::<T, 2>(&mut $a)
    };
    (mat4, $a:ident) => {
        &read_matrix::<T, 4>(&mut $a)
    };
    (three, $a:ident) => {
        core::array::from_fn::<T, 3, _>(|_| next(&mut $a))
    };
    (four, $a:ident) => {
        core::array::from_fn::<T, 4, _>(|_| next(&mut $a))
    };
}
dispatch! {
    2: gates::canonical_gate("a": scalar, "b": scalar, "c": scalar) [3] => mat;
    4: special::from_magic_basis("y": mat4) [32] => mat;
    5: kak::kak_decompose("u": mat4) [32] => kak;
    6: gates::kron("a": mat2, "b": mat2) [16] => mat;
    7: local::kron_factor("u": mat4) [32] => local;
    8: special::magic_basis("u": mat4) [32] => mat;
    9: invariants::makhlin_from_weyl("c": three) [3] => vals;
    10: invariants::makhlin_invariants("u": mat4) [32] => vals;
    13: gates::rx("theta": scalar) [1] => mat;
    14: gates::ry("theta": scalar) [1] => mat;
    15: gates::rz("theta": scalar) [1] => mat;
    16: special::special_unitary("u": mat4) [32] => special;
    17: symunitary::symmetric_unitary_eigen("m": mat4) [32] => eigen;
    19: gates::u3("theta": scalar, "phi": scalar, "lambda": scalar) [3] => mat;
    20: euler_zyz::u3_angles("u": mat2) [8] => euler;
    22: chamber::weyl_chamber("phases": four) [4] => chamber;
    23: weyl::weyl_coordinates("u": mat4) [32] => vals;
    24: euler_zxz::zxz_angles("u": mat2) [8] => euler;
    25: euler_zyz::zyz_angles("u": mat2) [8] => euler;
}
fn empty_detail() -> RmUnitaryErrorDetail {
    RmUnitaryErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
std::thread_local! {
    static STATE: RefCell<(Vec<f64>, Vec<f64>, RmUnitaryErrorDetail)> = RefCell::new((Vec::new(), Vec::new(), empty_detail()));
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.0.clear();
        s.0.resize(count as usize, 0.0);
        s.0.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.2 = match call::<T>(function, &s.0, &mut s.1) {
            Ok(()) => empty_detail(),
            Err(Fault::Core(e, names)) => ricemath_unitary_capi::fault_of(&e, names).detail(),
            Err(Fault::BadCall(text)) => {
                let mut d = empty_detail();
                d.code = RM_UNITARY_WASM_BAD_CALL;
                for (slot, byte) in d.reason.iter_mut().zip(text.bytes().take(127)) {
                    *slot = c_char::from_ne_bytes([byte]);
                }
                d
            }
        };
        if s.2.code != 0 {
            s.1.clear();
        }
        s.2.code
    })
}
fn kind_name(code: i32) -> *const c_char {
    if code & 255 == RM_UNITARY_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_unitary_capi::rm_unitary_error_kind_name(code)
    }
}
macro_rules! exports {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block;)*) => { $(
        #[doc = concat!("Module ABI: `", stringify!($name), "`; see docs/wasm.md for lifetime and call order.")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )* };
}
exports! {
    rm_unitary_wasm_args(count: u32) -> u32 { address(args_ptr(count)) };
    rm_unitary_wasm_call(function: u32) -> i32 { run::<f64>(function) };
    rm_unitary_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) };
    rm_unitary_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| address(s.1.as_ptr())) };
    rm_unitary_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.1.len()).unwrap_or(u32::MAX)) };
    rm_unitary_wasm_detail_ptr() -> u32 { STATE.with_borrow(|s| address(core::ptr::from_ref(&s.2))) };
    rm_unitary_wasm_function_count() -> u32 { 26 };
    rm_unitary_wasm_function_name(function: u32) -> u32 { FUNCTION_NAMES.get(function as usize).map_or(0, |s| address(s.as_ptr())) };
    rm_unitary_wasm_kind_name(code: i32) -> u32 { address(kind_name(code)) };
    rm_unitary_wasm_version() -> u32 { address(ricemath_unitary_capi::rm_unitary_version()) };
}
#[expect(
    clippy::cast_possible_truncation,
    reason = "The wasm32 ABI addresses are u32; native tests do not dereference exported addresses."
)]
fn address<T>(ptr: *const T) -> u32 {
    ptr as usize as u32
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_unitary::{Float, gates};
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    fn matrix<T: Float, const N: usize>(m: [[Complex<T>; N]; N]) -> Vec<f64> {
        m.into_iter()
            .flatten()
            .flat_map(|z| [z.re.to_f64(), z.im.to_f64()])
            .collect()
    }
    fn check<T: Float>(id: u32, args: &[f64], expected: Vec<f64>) {
        let mut out = vec![99.0];
        call::<T>(id, args, &mut out).unwrap();
        assert_eq!(bits(&out), bits(&expected), "function {id}");
    }
    fn fixed<T: Float>() {
        let t = T::from_f64;
        let ui = matrix(gates::rx(0.5_f64).unwrap());
        let u = read_matrix::<T, 2>(&mut ui.iter().copied().map(t));
        let v = gates::canonical_gate(t(0.1), t(0.2), t(0.3)).unwrap();
        let vi = matrix(gates::canonical_gate(0.1_f64, 0.2, 0.3).unwrap());
        let rounded = read_matrix::<T, 4>(&mut vi.iter().copied().map(t));
        for (id, expected) in [
            (13, gates::rx(t(0.5))),
            (14, gates::ry(t(0.5))),
            (15, gates::rz(t(0.5))),
        ] {
            check::<T>(id, &[0.5], matrix(expected.unwrap()));
        }
        check::<T>(2, &[0.1, 0.2, 0.3], matrix(v));
        check::<T>(
            19,
            &[0.1, 0.2, 0.3],
            matrix(gates::u3(t(0.1), t(0.2), t(0.3)).unwrap()),
        );
        check::<T>(
            6,
            &[ui.clone(), ui.clone()].concat(),
            matrix(gates::kron(&u, &u).unwrap()),
        );
        for (id, e) in [
            (20, ricemath_unitary::euler_zyz::u3_angles(&u)),
            (24, ricemath_unitary::euler_zxz::zxz_angles(&u)),
            (25, ricemath_unitary::euler_zyz::zyz_angles(&u)),
        ] {
            let e = e.unwrap();
            check::<T>(
                id,
                &ui,
                [e.theta, e.phi, e.lambda, e.phase]
                    .map(Float::to_f64)
                    .to_vec(),
            );
        }
        for (id, m) in [
            (4, ricemath_unitary::special::from_magic_basis(&rounded)),
            (8, ricemath_unitary::special::magic_basis(&rounded)),
        ] {
            check::<T>(id, &vi, matrix(m.unwrap()));
        }
        for (id, c) in [
            (
                10,
                ricemath_unitary::invariants::makhlin_invariants(&rounded),
            ),
            (23, ricemath_unitary::weyl::weyl_coordinates(&rounded)),
        ] {
            check::<T>(id, &vi, c.unwrap().map(Float::to_f64).to_vec());
        }
        check::<T>(
            9,
            &[0.1, 0.2, 0.3],
            ricemath_unitary::invariants::makhlin_from_weyl([t(0.1), t(0.2), t(0.3)])
                .unwrap()
                .map(Float::to_f64)
                .to_vec(),
        );
        let (x, g) = ricemath_unitary::special::special_unitary(&rounded).unwrap();
        check::<T>(16, &vi, [matrix(x), vec![g.to_f64()]].concat());
        let e = ricemath_unitary::symunitary::symmetric_unitary_eigen(&rounded).unwrap();
        check::<T>(
            17,
            &vi,
            e.phases
                .into_iter()
                .chain(e.o.into_iter().flatten())
                .map(Float::to_f64)
                .collect(),
        );
        let k = ricemath_unitary::kak::kak_decompose(&rounded).unwrap();
        check::<T>(
            5,
            &vi,
            [
                vec![k.phase.to_f64()],
                matrix(k.a0),
                matrix(k.a1),
                k.c.map(Float::to_f64).to_vec(),
                matrix(k.b0),
                matrix(k.b1),
            ]
            .concat(),
        );
        let product = matrix(
            gates::kron(&gates::rx(0.5_f64).unwrap(), &gates::rx(0.5_f64).unwrap()).unwrap(),
        );
        let p = read_matrix::<T, 4>(&mut product.iter().copied().map(t));
        let l = ricemath_unitary::local::kron_factor(&p).unwrap();
        check::<T>(
            7,
            &product,
            [vec![l.phase.to_f64()], matrix(l.a), matrix(l.b)].concat(),
        );
        let c =
            ricemath_unitary::chamber::weyl_chamber([t(0.3), t(-0.1), t(0.2), t(-0.4)]).unwrap();
        let mut expected: Vec<f64> = c
            .theta
            .into_iter()
            .chain(c.raw)
            .chain(c.c)
            .map(Float::to_f64)
            .collect();
        for m in c.moves {
            let m = ricemath_unitary_capi::RmUnitaryChamberMove::from(m);
            expected.extend([f64::from(m.kind), f64::from(m.a), f64::from(m.b)]);
        }
        expected.push(f64::from(u32::try_from(c.count).unwrap()));
        check::<T>(22, &[0.3, -0.1, 0.2, -0.4], expected);
    }
    #[test]
    fn fixed_bits() {
        fixed::<f64>();
        fixed::<f32>();
    }
    #[test]
    fn errors_and_state() {
        args_ptr(1);
        STATE.with_borrow_mut(|s| s.0[0] = f64::NAN);
        assert_eq!(run::<f64>(13), 257);
        let mut detail = empty_detail();
        let mut out = ricemath_unitary_capi::RmUnitaryMat2 {
            m: [[ricemath_unitary_capi::RmUnitaryComplex { re: 0.0, im: 0.0 }; 2]; 2],
        };
        // SAFETY: both output pointers refer to live, disjoint, aligned structs.
        assert_eq!(
            unsafe { ricemath_unitary_capi::rm_unitary_rx(f64::NAN, &mut out, &mut detail) },
            257
        );
        STATE.with_borrow(|s| {
            assert_eq!(s.2, detail);
            assert!(s.1.is_empty());
        });
        for (id, args, reason) in [
            (26, vec![], "unknown function"),
            (13, vec![0.0; 2], "argument count"),
            (0, vec![], "part 2"),
        ] {
            STATE.with_borrow_mut(|s| {
                s.0 = args;
                s.1 = vec![1.0];
            });
            assert_eq!(run::<f64>(id), 100);
            STATE.with_borrow(|s| {
                assert!(s.1.is_empty());
                assert_eq!(s.2.code, 100);
                assert!(s.2.field.iter().all(|b| *b == 0));
                assert_eq!(
                    s.2.reason
                        .iter()
                        .take(reason.len())
                        .map(|b| b.to_ne_bytes()[0])
                        .collect::<Vec<_>>(),
                    reason.as_bytes()
                );
            });
        }
        STATE.with_borrow_mut(|s| {
            s.0 = matrix(gates::canonical_gate(0.5_f64, 0.25, 0.125).unwrap())
        });
        assert_eq!(run::<f64>(7), 2);
        STATE.with_borrow_mut(|s| s.0 = vec![0.5]);
        assert_eq!(run::<f32>(13), 0);
        STATE.with_borrow(|s| {
            assert_eq!(s.2, empty_detail());
            assert_eq!(s.1.len(), 8);
        });
    }
    #[test]
    fn names_and_layout() {
        let text = include_str!("../../tests/fixtures.rs");
        let plan = text.split("const PLAN:").nth(1).unwrap();
        let names: Vec<_> = plan
            .lines()
            .skip(1)
            .take(26)
            .map(|s| s.trim().trim_end_matches(',').trim_matches('"'))
            .collect();
        assert_eq!(
            FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(),
            names
        );
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        // SAFETY: the C API returns a static terminated version string.
        assert_eq!(
            unsafe { CStr::from_ptr(ricemath_unitary_capi::rm_unitary_version()) }
                .to_str()
                .unwrap(),
            ricemath_unitary::VERSION
        );
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, reason), 80);
        assert_eq!(size_of::<RmUnitaryErrorDetail>(), 208);
    }
}
