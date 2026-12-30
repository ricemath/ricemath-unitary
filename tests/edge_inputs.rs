//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::euler_zxz::{xyx_angles, xzx_angles, yzy_angles};
use ricemath_unitary::euler_zyz::{psx_angles, zsx_angles};
use ricemath_unitary::fidelity::{
    canonical_average_gate_infidelity, canonical_overlap, canonical_process_fidelity,
};
use ricemath_unitary::gates::{controlled, cphase, fsim, rxx, ryy, rzz};
use ricemath_unitary::invariants::{
    entangling_power, entangling_power_from_weyl, locally_equivalent,
};
use ricemath_unitary::kak::{synthesize, three_cnot_angles, three_cnot_circuit};
use ricemath_unitary::local::{
    operator_entanglement, operator_entanglement_from_weyl, operator_schmidt_from_weyl,
};
use ricemath_unitary::weyl::{
    cnot_count, cnot_count_from_weyl, is_perfect_entangler, mirror_from_weyl,
    mirror_weyl_coordinates,
};
use ricemath_unitary::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// Runs each sweep; the first fault of each function is reported, all together.
macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {{
        let mut faults: Vec<String> = Vec::new();
        $(
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);
            }));
            if let Err(why) = outcome {
                let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
                faults.push(why.chars().take(300).collect());
            }
        )+
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }};
}

/// An element of a batch that failed makes the batch an error, as a caller sees it.
fn settled<R: Copy, const N: usize, E: Debug>(
    done: Result<(), BatchError>,
    out: [Result<R, E>; N],
) -> Result<[R; N], String> {
    done.map_err(|e| format!("{e:?}"))?;
    let mut values = Vec::new();
    for item in out {
        values.push(item.map_err(|e| format!("{e:?}"))?);
    }
    values.try_into().map_err(|_| "length".to_string())
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

/// The identity with the entries `(a, b)` and `(c, d)` on the diagonal and `(e, f)` off it.
fn m2(a: f64, b: f64, c_: f64, d: f64, e: f64, f: f64) -> Mat2<f64> {
    [[c(a, b), c(e, f)], [c(0.0, 0.0), c(c_, d)]]
}

/// The identity with the entries `(a, b)` and `(c, d)` at both ends of the diagonal and `(e, f)` in a corner.
fn m4(a: f64, b: f64, c_: f64, d: f64, e: f64, f: f64) -> Mat4<f64> {
    let z = c(0.0, 0.0);
    let o = c(1.0, 0.0);
    [
        [c(a, b), z, z, c(e, f)],
        [z, o, z, z],
        [z, z, o, z],
        [z, z, z, c(c_, d)],
    ]
}

fn flat<const N: usize>(u: &[[Complex<f64>; N]; N]) -> Vec<Complex<f64>> {
    u.iter().flatten().copied().collect()
}

#[test]
fn complex_numbers_never_panic() {
    // not here: new: a constructor with no check and no error
    // not here: real: a constructor with no check and no error
    // not here: zero: a constant with no argument
    // not here: one: a constant with no argument
    // not here: conj: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: norm_sqr: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: abs: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: scale: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: is_finite: a method that returns a bool
    // not here: arg: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: cis: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: mul_i: a method that returns a number, not a Result; NaN in gives NaN out by the rules of IEEE 754
    // not here: version: C only; the Rust form is the constant VERSION
    // not here: error_kind: C only
    // not here: error_kind_name: C only
    // not here: batch_kernel: names the kernel and takes no number
    // not here: force_scalar_kernel: a switch that takes a bool
    for x in SPECIAL {
        for y in SPECIAL {
            let z = c(x, y);
            let r = catch_unwind(|| {
                let _ = (z.conj(), z.norm_sqr(), z.abs(), z.scale(x), z.is_finite());
                let _ = (z.arg(), z.mul_i(), Complex::cis(x), Complex::real(y), z * z);
            });
            assert!(r.is_ok(), "panic in Complex methods at ({x:e}, {y:e})");
        }
    }
}

#[test]
fn gates() {
    sweeps! {
        rx(a = 0.7) => rx(a);
        ry(a = 0.7) => ry(a);
        rz(a = 0.7) => rz(a);
        rxx(a = 0.7) => rxx(a);
        ryy(a = 0.7) => ryy(a);
        rzz(a = 0.7) => rzz(a);
        cphase(a = 0.7) => cphase(a);
        fsim(a = 0.7, b = 0.3) => fsim(a, b);
        u3(a = 0.7, b = 0.3, e = 1.1) => u3(a, b, e);
        canonical_gate(a = 0.7, b = 0.3, e = 0.1) => canonical_gate(a, b, e);
        kron(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => kron(&m2(a, b, 1.0, 0.0, 0.0, 0.0), &m2(1.0, 0.0, e, f, 0.0, 0.0));
        controlled(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => controlled(&m2(a, b, e, f, g, h));
    }
}

#[test]
fn angles() {
    sweeps! {
        zyz_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => zyz_angles(&m2(a, b, e, f, g, h));
        u3_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => u3_angles(&m2(a, b, e, f, g, h));
        zsx_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => zsx_angles(&m2(a, b, e, f, g, h));
        psx_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => psx_angles(&m2(a, b, e, f, g, h));
        zxz_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => zxz_angles(&m2(a, b, e, f, g, h));
        xyx_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => xyx_angles(&m2(a, b, e, f, g, h));
        xzx_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => xzx_angles(&m2(a, b, e, f, g, h));
        yzy_angles(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => yzy_angles(&m2(a, b, e, f, g, h));
    }
}

#[test]
fn two_by_two_pairs_and_slices() {
    sweeps! {
        diamond_distance_one_qubit(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => diamond_distance_one_qubit(&m2(a, b, 1.0, 0.0, 0.0, 0.0), &m2(1.0, 0.0, e, f, 0.0, 0.0));
        frobenius_distance(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => frobenius_distance(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        phase_invariant_distance(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => phase_invariant_distance(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        trace_overlap(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => trace_overlap(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        process_fidelity(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => process_fidelity(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        average_gate_fidelity(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => average_gate_fidelity(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        average_gate_infidelity(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => average_gate_infidelity(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)));
        unitarity_defect(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => unitarity_defect(2, &flat(&m2(a, b, e, f, 0.0, 0.0)));
        frobenius_distance_4(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => frobenius_distance(4, &flat(&m4(a, b, e, f, 0.0, 0.0)), &flat(&m4(1.0, 0.0, 1.0, 0.0, 0.0, 0.0)));
        trace_overlap_4(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => trace_overlap(4, &flat(&m4(a, b, e, f, 0.0, 0.0)), &flat(&m4(1.0, 0.0, 1.0, 0.0, 0.0, 0.0)));
        unitarity_defect_4(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => unitarity_defect(4, &flat(&m4(a, b, e, f, 0.0, 0.0)));
        process_fidelity_4(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => process_fidelity(4, &flat(&m4(a, b, e, f, 0.0, 0.0)), &flat(&m4(1.0, 0.0, 1.0, 0.0, 0.0, 0.0)));
        diamond_distance_from_phases(a = 0.3, b = -0.1, e = 0.2) => diamond_distance_from_phases(&[a, b, e]);
    }
}

#[test]
fn batches() {
    sweeps! {
        frobenius_distance_batch(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => {
            let mut out = [Ok(0.0); 1];
            settled(frobenius_distance_batch(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)), &mut out), out)
        };
        trace_overlap_batch(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => {
            let mut out = [Ok(c(0.0, 0.0)); 1];
            settled(trace_overlap_batch(2, &flat(&m2(a, b, 1.0, 0.0, 0.0, 0.0)), &flat(&m2(1.0, 0.0, e, f, 0.0, 0.0)), &mut out), out)
        };
        kron_batch(a = 1.0, b = 0.0, e = 1.0, f = 0.0) => {
            let mut out = [Ok(m4(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)); 1];
            settled(kron_batch(&[m2(a, b, 1.0, 0.0, 0.0, 0.0)], &[m2(1.0, 0.0, e, f, 0.0, 0.0)], &mut out), out)
        };
    }
}

#[test]
fn four_by_four_gates() {
    sweeps! {
        kak_decompose(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => kak_decompose(&m4(a, b, e, f, g, h));
        synthesize(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => synthesize(&m4(a, b, e, f, g, h));
        kron_factor(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => kron_factor(&m4(a, b, e, f, g, h));
        special_unitary(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => special_unitary(&m4(a, b, e, f, g, h));
        magic_basis(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => magic_basis(&m4(a, b, e, f, g, h));
        from_magic_basis(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => from_magic_basis(&m4(a, b, e, f, g, h));
        symmetric_unitary_eigen(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => symmetric_unitary_eigen(&m4(a, b, e, f, g, h));
        makhlin_invariants(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => makhlin_invariants(&m4(a, b, e, f, g, h));
        entangling_power(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => entangling_power(&m4(a, b, e, f, g, h));
        operator_entanglement(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => operator_entanglement(&m4(a, b, e, f, g, h));
        weyl_coordinates(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => weyl_coordinates(&m4(a, b, e, f, g, h));
        mirror_weyl_coordinates(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 0.0) => mirror_weyl_coordinates(&m4(a, b, e, f, g, h));
        cnot_count(a = 1.0, b = 0.0, e = 1.0, f = 0.0, h = 1e-9) => cnot_count(&m4(a, b, e, f, 0.0, 0.0), h);
        locally_equivalent(a = 1.0, b = 0.0, e = 1.0, f = 0.0, g = 0.0, h = 1e-9) => locally_equivalent(&m4(a, b, e, f, g, 0.0), &m4(1.0, 0.0, 1.0, 0.0, 0.0, 0.0), h);
    }
}

#[test]
fn weyl_coordinates_in() {
    sweeps! {
        weyl_chamber(a = 0.3, b = -0.1, e = 0.2, f = -0.4) => weyl_chamber([a, b, e, f]);
        makhlin_from_weyl(a = 0.6, b = 0.3, e = 0.1) => makhlin_from_weyl([a, b, e]);
        entangling_power_from_weyl(a = 0.6, b = 0.3, e = 0.1) => entangling_power_from_weyl([a, b, e]);
        operator_schmidt_from_weyl(a = 0.6, b = 0.3, e = 0.1) => operator_schmidt_from_weyl([a, b, e]);
        operator_entanglement_from_weyl(a = 0.6, b = 0.3, e = 0.1) => operator_entanglement_from_weyl([a, b, e]);
        three_cnot_angles(a = 0.6, b = 0.3, e = 0.1) => three_cnot_angles([a, b, e]);
        three_cnot_circuit(a = 0.6, b = 0.3, e = 0.1) => three_cnot_circuit([a, b, e]);
        mirror_from_weyl(a = 0.6, b = 0.3, e = 0.1) => mirror_from_weyl([a, b, e]);
        is_perfect_entangler(a = 0.6, b = 0.3, e = 0.1) => is_perfect_entangler([a, b, e]);
        cnot_count_from_weyl(a = 0.6, b = 0.3, e = 0.1, f = 1e-9) => cnot_count_from_weyl([a, b, e], f);
        canonical_overlap(a = 0.6, b = 0.3, e = 0.1, f = 0.5, g = 0.2, h = -0.1) => canonical_overlap([a, b, e], [f, g, h]);
        canonical_process_fidelity(a = 0.6, b = 0.3, e = 0.1, f = 0.5, g = 0.2, h = -0.1) => canonical_process_fidelity([a, b, e], [f, g, h]);
        canonical_average_gate_infidelity(a = 0.6, b = 0.3, e = 0.1, f = 0.5, g = 0.2, h = -0.1) => canonical_average_gate_infidelity([a, b, e], [f, g, h]);
    }
}

/// Whole numbers: the dimension takes 0, the largest value, and values near it.
#[test]
fn dimensions_and_wrong_lengths() {
    let id2 = flat(&m2(1.0, 0.0, 1.0, 0.0, 0.0, 0.0));
    let id4 = flat(&m4(1.0, 0.0, 1.0, 0.0, 0.0, 0.0));
    for d in [0, 1, 2, 3, 4, 16, 17, usize::MAX, usize::MAX - 1, 1 << 32] {
        for u in [&id2[..], &id4[..], &[][..], &id4[..3], &id4[..15]] {
            let name = format!("d = {d}, length {}", u.len());
            run(&name, &[], || unitarity_defect(d, u));
            run(&name, &[], || frobenius_distance(d, u, &id4));
            run(&name, &[], || phase_invariant_distance(d, u, u));
            run(&name, &[], || trace_overlap(d, u, &id2));
            run(&name, &[], || process_fidelity(d, u, u));
            run(&name, &[], || average_gate_fidelity(d, u, u));
            run(&name, &[], || average_gate_infidelity(d, &id4, u));
            let mut out = [Ok(0.0); 2];
            run(&name, &[], || frobenius_distance_batch(d, u, u, &mut out));
            let mut out = [Ok(c(0.0, 0.0)); 3];
            run(&name, &[], || trace_overlap_batch(d, u, &id4, &mut out));
        }
    }
    let mut none: [Result<f64, Error>; 0] = [];
    run("empty out", &[], || {
        frobenius_distance_batch(2, &id2, &id2, &mut none)
    });
    run("empty phases", &[], || {
        diamond_distance_from_phases::<f64>(&[])
    });
    run("17 phases", &[], || {
        diamond_distance_from_phases(&[0.1; 17])
    });
    let mut out = [Ok(m4(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)); 2];
    run("kron_batch lengths", &[], || {
        kron_batch(&[m2(1.0, 0.0, 1.0, 0.0, 0.0, 0.0)], &[], &mut out)
    });
    run("kron_batch empty", &[], || {
        kron_batch::<f64>(&[], &[], &mut [])
    });
}
