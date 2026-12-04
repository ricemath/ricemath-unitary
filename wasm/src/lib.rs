//! Plain C ABI for WebAssembly: one instance is for one thread.
//! A Rust panic is a trap; the module allocates its argument and result lists.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_unitary::{Complex, Float};
use ricemath_unitary_capi::RmUnitaryErrorDetail;

macro_rules! names {
    ($($name:literal),* $(,)?) => {
        /// Numbered functions, in fixture PLAN order.
        pub const FUNCTION_NAMES: [&CStr; 26] = [$($name),*];
    };
}
names! {
    c"average_gate_fidelity", c"average_gate_infidelity", c"canonical_gate",
    c"frobenius_distance", c"from_magic_basis", c"kak_decompose", c"kron",
    c"kron_factor", c"magic_basis", c"makhlin_from_weyl", c"makhlin_invariants",
    c"phase_invariant_distance", c"process_fidelity", c"rx", c"ry", c"rz",
    c"special_unitary", c"symmetric_unitary_eigen", c"trace_overlap", c"u3",
    c"u3_angles", c"unitarity_defect", c"weyl_chamber", c"weyl_coordinates",
    c"zxz_angles", c"zyz_angles",
}
/// Invalid function number, argument count, or slice encoding.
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
// The bounded search accepts exact integers, including signed zero, without a lossy cast.
fn bounded_integer(value: f64) -> Result<usize, Fault> {
    (0_u16..=256)
        .find(|n| f64::from(*n).to_bits() == (value + 0.0).to_bits())
        .map(usize::from)
        .ok_or(Fault::BadCall("dimension or length"))
}
fn slice_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let [d, u_len, rest @ ..] = args else {
        return Err(Fault::BadCall("missing dimension or length"));
    };
    let (d, u_len) = (bounded_integer(*d)?, bounded_integer(*u_len)?);
    let (u, v) = rest
        .split_at_checked(2 * u_len)
        .ok_or(Fault::BadCall("slice length exceeds arguments"))?;
    if v.len() % 2 != 0 || v.len() / 2 > 256 || (function == 21 && !v.is_empty()) {
        return Err(Fault::BadCall("slice remainder"));
    }
    let read = |a: &[f64]| {
        let mut a = a.iter().copied().map(T::from_f64);
        (0..a.len() / 2)
            .map(|_| Complex::new(next(&mut a), next(&mut a)))
            .collect::<Vec<_>>()
    };
    let (u, v) = (read(u), read(v));
    let names: &[&str] = if function == 21 {
        &["d", "u", "u_len", "out"]
    } else {
        &["d", "u", "u_len", "v", "v_len", "out"]
    };
    let scalar = match function {
        0 => ricemath_unitary::fidelity::average_gate_fidelity(d, &u, &v),
        1 => ricemath_unitary::fidelity::average_gate_infidelity(d, &u, &v),
        3 => ricemath_unitary::distance::frobenius_distance(d, &u, &v),
        11 => ricemath_unitary::distance::phase_invariant_distance(d, &u, &v),
        12 => ricemath_unitary::fidelity::process_fidelity(d, &u, &v),
        18 => {
            let z = ricemath_unitary::overlap::trace_overlap(d, &u, &v)
                .map_err(|e| Fault::Core(e, names))?;
            values(out, [z.re, z.im]);
            return Ok(());
        }
        21 => ricemath_unitary::overlap::unitarity_defect(d, &u),
        _ => return Err(Fault::BadCall("unknown slice function")),
    }
    .map_err(|e| Fault::Core(e, names))?;
    values(out, [scalar]);
    Ok(())
}
macro_rules! dispatch {
    ($out:ident, $v:ident; $($id:literal: $module:ident::$f:ident ($($name:literal: $arg:ident),*) [$count:literal; $($outname:literal),+] => $body:expr;)*) => {
        /// Call a numbered function with flat f64 arguments, rounded to T first.
        /// # Errors
        /// Returns a bad call for invalid shape/number, or the unchanged core error.
        pub fn call<T: Float>(function: u32, args: &[f64], $out: &mut Vec<f64>) -> Result<(), Fault> {
            $out.clear();
            match function {
                $($id => {
                    if function != 273 && args.len() != $count { return Err(Fault::BadCall("argument count")); }
                    let mut a = args.iter().copied().map(T::from_f64);
                    let $v = ricemath_unitary::$module::$f($(input!($arg, a)),*)
                        .map_err(|e| Fault::Core(e, &[$($name,)* $($outname),+]))?;
                    $body;
                },)*
                0 | 1 | 3 | 11 | 12 | 18 | 21 => slice_call::<T>(function, args, $out)?,
                _ => return Err(Fault::BadCall("unknown function")),
            }
            Ok(())
        }
    };
}
macro_rules! input {
    (slice, $a:ident) => {
        &$a.by_ref().collect::<Vec<_>>()
    };
    (scalar, $a:ident) => {
        next(&mut $a)
    };
    (mat, $a:ident) => {
        &read_matrix(&mut $a)
    };
    (array, $a:ident) => {
        core::array::from_fn(|_| next(&mut $a))
    };
}
dispatch! { out, v;
    2: gates::canonical_gate("a": scalar, "b": scalar, "c": scalar) [3; "out"] => matrix(out, v);
    4: special::from_magic_basis("y": mat) [32; "out"] => matrix(out, v);
    5: kak::kak_decompose("u": mat) [32; "out"] => { values(out, [v.phase]); matrix(out, v.a0); matrix(out, v.a1); values(out, v.c); matrix(out, v.b0); matrix(out, v.b1); };
    6: gates::kron("a": mat, "b": mat) [16; "out"] => matrix(out, v);
    7: local::kron_factor("u": mat) [32; "out"] => { values(out, [v.phase]); matrix(out, v.a); matrix(out, v.b); };
    8: special::magic_basis("u": mat) [32; "out"] => matrix(out, v);
    9: invariants::makhlin_from_weyl("c": array) [3; "out"] => values(out, v);
    10: invariants::makhlin_invariants("u": mat) [32; "out"] => values(out, v);
    13: gates::rx("theta": scalar) [1; "out"] => matrix(out, v);
    14: gates::ry("theta": scalar) [1; "out"] => matrix(out, v);
    15: gates::rz("theta": scalar) [1; "out"] => matrix(out, v);
    16: special::special_unitary("u": mat) [32; "out_x", "out_g"] => { matrix(out, v.0); values(out, [v.1]); };
    17: symunitary::symmetric_unitary_eigen("m": mat) [32; "out"] => { values(out, v.phases); values(out, v.o.into_iter().flatten()); };
    19: gates::u3("theta": scalar, "phi": scalar, "lambda": scalar) [3; "out"] => matrix(out, v);
    20: euler_zyz::u3_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    22: chamber::weyl_chamber("phases": array) [4; "out"] => { values(out, v.theta); values(out, v.raw); values(out, v.c); for m in v.moves { let m = ricemath_unitary_capi::RmUnitaryChamberMove::from(m); out.extend([f64::from(m.kind), f64::from(m.a), f64::from(m.b)]); } out.push(f64::from(u32::try_from(v.count).unwrap_or(u32::MAX))); };
    23: weyl::weyl_coordinates("u": mat) [32; "out"] => values(out, v);
    24: euler_zxz::zxz_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    25: euler_zyz::zyz_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    256: euler_zxz::xyx_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    257: euler_zxz::xzx_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    258: euler_zxz::yzy_angles("u": mat) [8; "out"] => values(out, [v.theta, v.phi, v.lambda, v.phase]);
    259: euler_zyz::zsx_angles("u": mat) [8; "out"] => values(out, v);
    260: euler_zyz::psx_angles("u": mat) [8; "out"] => values(out, v);
    261: gates::rxx("theta": scalar) [1; "out"] => matrix(out, v);
    262: gates::ryy("theta": scalar) [1; "out"] => matrix(out, v);
    263: gates::rzz("theta": scalar) [1; "out"] => matrix(out, v);
    264: gates::cphase("phi": scalar) [1; "out"] => matrix(out, v);
    265: gates::fsim("theta": scalar, "phi": scalar) [2; "out"] => matrix(out, v);
    266: gates::controlled("u": mat) [8; "out"] => matrix(out, v);
    267: invariants::entangling_power_from_weyl("c": array) [3; "out"] => values(out, [v]);
    268: invariants::entangling_power("u": mat) [32; "out"] => values(out, [v]);
    269: invariants::locally_equivalent("u": mat, "v": mat, "tol": scalar) [65; "out"] => out.push(f64::from(v));
    270: local::operator_schmidt_from_weyl("c": array) [3; "out"] => values(out, v);
    271: local::operator_entanglement_from_weyl("c": array) [3; "out"] => values(out, [v]);
    272: local::operator_entanglement("u": mat) [32; "out"] => values(out, [v]);
    273: distance::diamond_distance_from_phases("phases": slice) [0; "out"] => values(out, [v]);
    274: distance::diamond_distance_one_qubit("u": mat, "v": mat) [16; "out"] => values(out, [v]);
    275: fidelity::canonical_overlap("c": array, "e": array) [6; "out"] => values(out, [v.re, v.im]);
    276: fidelity::canonical_process_fidelity("c": array, "e": array) [6; "out"] => values(out, [v]);
    277: fidelity::canonical_average_gate_infidelity("c": array, "e": array) [6; "out"] => values(out, [v]);
    278: kak::three_cnot_angles("c": array) [3; "out"] => values(out, v);
    279: kak::three_cnot_circuit("angles": array) [3; "out"] => matrix(out, v);
    280: kak::synthesize("u": mat) [32; "out"] => matrix(out, v);
    281: weyl::mirror_weyl_coordinates("u": mat) [32; "out"] => values(out, v);
    282: weyl::mirror_from_weyl("c": array) [3; "out"] => values(out, v);
    283: weyl::cnot_count_from_weyl("c": array, "tol": scalar) [4; "out"] => out.push(f64::from(v));
    284: weyl::cnot_count("u": mat, "tol": scalar) [33; "out"] => out.push(f64::from(v));
    285: weyl::is_perfect_entangler("c": array) [3; "out"] => out.push(f64::from(v));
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
    rm_unitary_wasm_xyx_angles() -> i32 { run::<f64>(256) };
    rm_unitary_wasm_xzx_angles() -> i32 { run::<f64>(257) };
    rm_unitary_wasm_xyx_angles_f32() -> i32 { run::<f32>(256) };
    rm_unitary_wasm_xzx_angles_f32() -> i32 { run::<f32>(257) };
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
    use ricemath_unitary::{
        chamber, euler_zxz, euler_zyz, gates, invariants, kak, local, special, symunitary, weyl,
    };
    fn matrix<T: Float, const N: usize>(m: [[Complex<T>; N]; N]) -> Vec<f64> {
        m.into_iter()
            .flatten()
            .flat_map(|z| [z.re.to_f64(), z.im.to_f64()])
            .collect()
    }
    fn rounded<T: Float, const N: usize>(m: [[Complex<f64>; N]; N]) -> [[Complex<T>; N]; N] {
        m.map(|r| r.map(|z| Complex::new(T::from_f64(z.re), T::from_f64(z.im))))
    }
    macro_rules! checks {
        ($t:ty; $($id:literal: $args:expr => $expected:expr;)*) => { $(
            let mut out = vec![99.0];
            call::<$t>($id, $args, &mut out).unwrap();
            let expected: Vec<f64> = $expected;
            assert_eq!(out.into_iter().map(f64::to_bits).collect::<Vec<_>>(), expected.into_iter().map(f64::to_bits).collect::<Vec<_>>(), "function {}", $id);
        )* };
    }
    fn fixed<T: Float>() {
        chamber_bits::<T>();
        let t = T::from_f64;
        let ui = matrix(gates::rx(0.5_f64).unwrap());
        let vi = matrix(gates::canonical_gate(0.1_f64, 0.2, 0.3).unwrap());
        let u = rounded::<T, 2>(gates::rx(0.5_f64).unwrap());
        let v = rounded::<T, 4>(gates::canonical_gate(0.1_f64, 0.2, 0.3).unwrap());
        let euler = |e: ricemath_unitary::EulerAngles<T>| {
            [e.theta, e.phi, e.lambda, e.phase]
                .map(Float::to_f64)
                .to_vec()
        };
        let (x, g) = special::special_unitary(&v).unwrap();
        let e = symunitary::symmetric_unitary_eigen(&v).unwrap();
        let k = kak::kak_decompose(&v).unwrap();
        let product_core =
            gates::kron(&gates::rx(0.5_f64).unwrap(), &gates::rx(0.5_f64).unwrap()).unwrap();
        let product = matrix(product_core);
        let l = local::kron_factor(&rounded::<T, 4>(product_core)).unwrap();
        checks! { T;
            13: &[0.5] => matrix(gates::rx(t(0.5)).unwrap());
            14: &[0.5] => matrix(gates::ry(t(0.5)).unwrap());
            15: &[0.5] => matrix(gates::rz(t(0.5)).unwrap());
            2: &[0.1, 0.2, 0.3] => matrix(gates::canonical_gate(t(0.1), t(0.2), t(0.3)).unwrap());
            19: &[0.1, 0.2, 0.3] => matrix(gates::u3(t(0.1), t(0.2), t(0.3)).unwrap());
            6: &[ui.clone(), ui.clone()].concat() => matrix(gates::kron(&u, &u).unwrap());
            20: &ui => euler(euler_zyz::u3_angles(&u).unwrap());
            24: &ui => euler(euler_zxz::zxz_angles(&u).unwrap());
            25: &ui => euler(euler_zyz::zyz_angles(&u).unwrap());
            4: &vi => matrix(special::from_magic_basis(&v).unwrap());
            8: &vi => matrix(special::magic_basis(&v).unwrap());
            10: &vi => invariants::makhlin_invariants(&v).unwrap().map(Float::to_f64).to_vec();
            23: &vi => weyl::weyl_coordinates(&v).unwrap().map(Float::to_f64).to_vec();
            9: &[0.1, 0.2, 0.3] => invariants::makhlin_from_weyl([t(0.1), t(0.2), t(0.3)]).unwrap().map(Float::to_f64).to_vec();
            16: &vi => [matrix(x), vec![g.to_f64()]].concat();
            17: &vi => e.phases.into_iter().chain(e.o.into_iter().flatten()).map(Float::to_f64).collect();
            5: &vi => [vec![k.phase.to_f64()], matrix(k.a0), matrix(k.a1), k.c.map(Float::to_f64).to_vec(), matrix(k.b0), matrix(k.b1)].concat();
            7: &product => [vec![l.phase.to_f64()], matrix(l.a), matrix(l.b)].concat();
        }
    }
    fn chamber_bits<T: Float>() {
        let t = T::from_f64;
        checks! { T;
            22: &[0.3, -0.1, 0.2, -0.4] => {
                let c = chamber::weyl_chamber([t(0.3), t(-0.1), t(0.2), t(-0.4)]).unwrap();
                let mut v: Vec<_> = c.theta.into_iter().chain(c.raw).chain(c.c).map(Float::to_f64).collect();
                for m in c.moves {
                    let m = ricemath_unitary_capi::RmUnitaryChamberMove::from(m);
                    v.extend([f64::from(m.kind), f64::from(m.a), f64::from(m.b)]);
                }
                v.push(f64::from(u32::try_from(c.count).unwrap())); v
            };
        }
    }
    #[test]
    fn fixed_bits() {
        fixed::<f64>();
        fixed::<f32>();
        other_euler_bits::<f64>();
        other_euler_bits::<f32>();
    }
    fn other_euler_bits<T: Float>() {
        for theta in [0.0, 0.3, core::f64::consts::PI, -0.7] {
            let input = gates::u3(theta, 0.4, -0.2).unwrap();
            let u = rounded::<T, 2>(input);
            let args = matrix(input);
            let euler = |e: ricemath_unitary::EulerAngles<T>| {
                [e.theta, e.phi, e.lambda, e.phase]
                    .map(Float::to_f64)
                    .to_vec()
            };
            checks! { T;
                256: &args => euler(euler_zxz::xyx_angles(&u).unwrap());
                257: &args => euler(euler_zxz::xzx_angles(&u).unwrap());
            }
        }
    }
    #[test]
    fn excel_extension_bits() {
        extension_bits::<f64>();
        extension_bits::<f32>();
    }
    fn extension_bits<T: Float>() {
        let t = T::from_f64;
        for angle in [0.0, 0.3, -0.7, core::f64::consts::PI] {
            let u = gates::rx(t(angle)).unwrap();
            let v = gates::canonical_gate(t(angle), t(0.1), t(-0.2)).unwrap();
            let a = matrix(u);
            let b = matrix(v);
            let c = [t(angle), t(0.1), t(-0.2)];
            let ca = c.map(Float::to_f64);
            let pair = [b.clone(), b.clone(), vec![0.0]].concat();
            let e = euler_zxz::yzy_angles(&u).unwrap();
            checks! { T;
                258: &a => [e.theta, e.phi, e.lambda, e.phase].map(Float::to_f64).to_vec();
                259: &a => euler_zyz::zsx_angles(&u).unwrap().map(Float::to_f64).to_vec();
                260: &a => euler_zyz::psx_angles(&u).unwrap().map(Float::to_f64).to_vec();
                261: &[angle] => matrix(gates::rxx(t(angle)).unwrap());
                262: &[angle] => matrix(gates::ryy(t(angle)).unwrap());
                263: &[angle] => matrix(gates::rzz(t(angle)).unwrap());
                264: &[angle] => matrix(gates::cphase(t(angle)).unwrap());
                265: &[angle, 0.1] => matrix(gates::fsim(t(angle), t(0.1)).unwrap());
                266: &a => matrix(gates::controlled(&u).unwrap());
                267: &ca => vec![invariants::entangling_power_from_weyl(c).unwrap().to_f64()];
                268: &b => vec![invariants::entangling_power(&v).unwrap().to_f64()];
                269: &pair => vec![f64::from(invariants::locally_equivalent(&v, &v, T::ZERO).unwrap())];
                270: &ca => local::operator_schmidt_from_weyl(c).unwrap().map(Float::to_f64).to_vec();
                271: &ca => vec![local::operator_entanglement_from_weyl(c).unwrap().to_f64()];
                272: &b => vec![local::operator_entanglement(&v).unwrap().to_f64()];
            }
        }
    }
    #[test]
    fn errors_and_state() {
        args_ptr(1);
        STATE.with_borrow_mut(|s| s.0[0] = f64::NAN);
        assert_eq!(run::<f64>(13), 257);
        let mut detail = empty_detail();
        let mut output = ricemath_unitary_capi::RmUnitaryMat2::from([[Complex::zero(); 2]; 2]);
        // SAFETY: output and detail are live, aligned, disjoint structs.
        let code = unsafe {
            ricemath_unitary_capi::rm_unitary_rx(f64::NAN, &raw mut output, &raw mut detail)
        };
        assert_eq!(code, 257);
        STATE.with_borrow(|s| assert_eq!(s.2, detail));
        for id in [26, 13] {
            let (args, text) = match id {
                26 => (vec![], "unknown function"),
                _ => (vec![0.0; 2], "argument count"),
            };
            STATE.with_borrow_mut(|s| *s = (args, vec![1.0], empty_detail()));
            assert_eq!(run::<f64>(id), 100);
            STATE.with_borrow(|s| {
                assert_eq!((s.1.len(), s.2.code, s.2.field), (0, 100, [0; 32]));
                let reason = s.2.reason.map(|b| b.to_ne_bytes()[0]);
                assert_eq!(&reason[..text.len()], text.as_bytes());
                assert!(reason[text.len()..].iter().all(|b| *b == 0));
            });
        }
        STATE.with_borrow_mut(|s| {
            s.0 = matrix(gates::canonical_gate(0.5_f64, 0.25, 0.125).unwrap());
        });
        assert_eq!(run::<f64>(7), 2);
        STATE.with_borrow_mut(|s| s.0 = vec![0.5]);
        assert_eq!(run::<f32>(13), 0);
        STATE.with_borrow(|s| assert_eq!((s.2, s.1.len()), (empty_detail(), 8)));
    }
    fn slice_parity<T: Float>(
        id: u32,
        args: Vec<f64>,
        expected: Result<Vec<f64>, ricemath_unitary::Error>,
        code: i32,
        detail: RmUnitaryErrorDetail,
        c_out: &[f64],
    ) {
        STATE.with_borrow_mut(|s| *s = (args, vec![99.0], empty_detail()));
        assert_eq!(run::<T>(id), code, "function {id}");
        STATE.with_borrow(|s| {
            assert_eq!(s.2, detail, "function {id}");
            match expected {
                Ok(out) => {
                    assert_eq!(code, 0);
                    let bits = |v: &[f64]| v.iter().copied().map(f64::to_bits).collect::<Vec<_>>();
                    assert_eq!(bits(&s.1), bits(&out), "core function {id}");
                    assert_eq!(bits(&s.1), bits(c_out), "C function {id}");
                }
                Err(e) => {
                    let names: &[&str] = if id == 21 {
                        &["d", "u", "u_len", "out"]
                    } else {
                        &["d", "u", "u_len", "v", "v_len", "out"]
                    };
                    assert_eq!(detail, ricemath_unitary_capi::fault_of(&e, names).detail());
                    assert_eq!(s.1.len(), 0);
                }
            }
        });
    }
    macro_rules! slice_precision {
        ($name:ident, $t:ty, $defect:ident, $trace:ident; $($id:literal: $module:ident::$core:ident, $c:ident;)*) => {
            #[test]
            fn $name() {
                use ricemath_unitary_capi::*;
                let u = rounded::<$t, 2>(gates::rx(0.5_f64).unwrap()).into_iter().flatten().collect::<Vec<_>>();
                let v = rounded::<$t, 2>(gates::ry(0.5_f64).unwrap()).into_iter().flatten().collect::<Vec<_>>();
                let one = vec![Complex::new(<$t>::ZERO, <$t>::ONE)];
                let full = (0..256).map(|i| if i / 16 == i % 16 { Complex::one() } else { Complex::zero() }).collect::<Vec<_>>();
                for (d, u, v) in [(2_u16, u.clone(), v.clone()), (1, one.clone(), one), (16, full.clone(), full),
                    (17, u.clone(), v.clone()), (0, u.clone(), v.clone()),
                    (2, u.clone(), v.iter().copied().take(3).collect()),
                    (2, vec![], v.clone()), (2, u.clone(), vec![])] {
                    let cu = u.iter().copied().map(RmUnitaryComplex::from).collect::<Vec<_>>();
                    let cv = v.iter().copied().map(RmUnitaryComplex::from).collect::<Vec<_>>();
                    let flat = |a: &[Complex<$t>]| a.iter().flat_map(|z| [z.re.to_f64(), z.im.to_f64()]).collect::<Vec<_>>();
                    let mut args = vec![f64::from(d), f64::from(u32::try_from(u.len()).unwrap())];
                    args.extend(flat(&u));
                    let single = args.clone();
                    args.extend(flat(&v));
                    $(
                        let mut detail = empty_detail();
                        let mut out = <$t>::ZERO;
                        // SAFETY: live readable slices (also when empty) and disjoint writable outputs.
                        let code = unsafe { $c(usize::from(d), cu.as_ptr(), cu.len(), cv.as_ptr(), cv.len(), &raw mut out, &raw mut detail) };
                        let expected = ricemath_unitary::$module::$core(usize::from(d), &u, &v).map(|x| vec![x.to_f64()]);
                        slice_parity::<$t>($id, args.clone(), expected, code, detail, &[out.to_f64()]);
                    )*
                    let mut detail = empty_detail();
                    let mut out = RmUnitaryComplex { re: <$t>::ZERO, im: <$t>::ZERO };
                    // SAFETY: live readable slices and disjoint writable outputs.
                    let code = unsafe { $trace(usize::from(d), cu.as_ptr(), cu.len(), cv.as_ptr(), cv.len(), &raw mut out, &raw mut detail) };
                    let expected = ricemath_unitary::overlap::trace_overlap(usize::from(d), &u, &v).map(|z| vec![z.re.to_f64(), z.im.to_f64()]);
                    slice_parity::<$t>(18, args, expected, code, detail, &[out.re.to_f64(), out.im.to_f64()]);
                    let mut out = <$t>::ZERO;
                    // SAFETY: live readable slice and disjoint writable outputs.
                    let code = unsafe { $defect(usize::from(d), cu.as_ptr(), cu.len(), &raw mut out, &raw mut detail) };
                    let expected = ricemath_unitary::overlap::unitarity_defect(usize::from(d), &u).map(|x| vec![x.to_f64()]);
                    slice_parity::<$t>(21, single, expected, code, detail, &[out.to_f64()]);
                }
            }
        };
    }
    slice_precision! { slice_f64, f64, rm_unitary_unitarity_defect, rm_unitary_trace_overlap;
        0: fidelity::average_gate_fidelity, rm_unitary_average_gate_fidelity;
        1: fidelity::average_gate_infidelity, rm_unitary_average_gate_infidelity;
        3: distance::frobenius_distance, rm_unitary_frobenius_distance;
        11: distance::phase_invariant_distance, rm_unitary_phase_invariant_distance;
        12: fidelity::process_fidelity, rm_unitary_process_fidelity;
    }
    slice_precision! { slice_f32, f32, rm_unitary_unitarity_defect_f32, rm_unitary_trace_overlap_f32;
        0: fidelity::average_gate_fidelity, rm_unitary_average_gate_fidelity_f32;
        1: fidelity::average_gate_infidelity, rm_unitary_average_gate_infidelity_f32;
        3: distance::frobenius_distance, rm_unitary_frobenius_distance_f32;
        11: distance::phase_invariant_distance, rm_unitary_phase_invariant_distance_f32;
        12: fidelity::process_fidelity, rm_unitary_process_fidelity_f32;
    }
    #[test]
    fn malformed_slice_calls() {
        for id in [0, 1, 3, 11, 12, 18, 21] {
            for args in [
                vec![],
                vec![1.0],
                vec![1.5, 0.0],
                vec![1.000_000_000_01, 0.0],
                vec![257.0, 0.0],
                vec![f64::NAN, 0.0],
                vec![-1.0, 0.0],
                vec![f64::INFINITY, 0.0],
                vec![1.0, 1.5],
                vec![1.0, f64::NAN],
                vec![1.0, -1.0],
                vec![1.0, 257.0],
                vec![1.0, 1.0],
                vec![1.0, 0.0, 0.0],
                [vec![1.0, 0.0], vec![0.0; 514]].concat(),
                [vec![1.0, 257.0], vec![0.0; 514]].concat(),
            ] {
                for single in [false, true] {
                    STATE.with_borrow_mut(|s| *s = (args.clone(), vec![99.0], empty_detail()));
                    assert_eq!(
                        if single {
                            run::<f32>(id)
                        } else {
                            run::<f64>(id)
                        },
                        100
                    );
                    STATE.with_borrow(|s| assert_eq!(s.1.len(), 0));
                }
            }
        }
        STATE.with_borrow_mut(|s| s.0 = vec![1.0, 0.0, 1.0, 0.0]);
        assert_eq!(run::<f64>(21), 100);
        STATE.with_borrow(|s| assert_eq!(s.1.len(), 0));
    }
    #[test]
    fn names_and_layout() {
        let names: Vec<_> = include_str!("../../tests/fixtures.rs")
            .split("const PLAN:")
            .nth(1)
            .unwrap()
            .lines()
            .skip(1)
            .take(26)
            .map(|s| s.trim().trim_end_matches(',').trim_matches('"'))
            .collect();
        assert_eq!(
            FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(),
            names
        );
        // SAFETY: kind_name returns a static terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        // SAFETY: the C API returns a static terminated version string.
        let version = unsafe { CStr::from_ptr(ricemath_unitary_capi::rm_unitary_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_unitary::VERSION);
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmUnitaryErrorDetail, reason), 80);
        assert_eq!(size_of::<RmUnitaryErrorDetail>(), 208);
    }
}
