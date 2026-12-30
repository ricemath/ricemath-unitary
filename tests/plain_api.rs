//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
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
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn u2() -> Mat2<f64> {
    u3(0.731, 1.137, -0.419).unwrap()
}

fn v2() -> Mat2<f64> {
    u3(2.113, -0.371, 0.937).unwrap()
}

fn g4() -> Mat4<f64> {
    fsim(0.537, 0.771).unwrap()
}

fn h4() -> Mat4<f64> {
    kron(&u2(), &v2()).unwrap()
}

fn c4() -> Mat4<f64> {
    canonical_gate(0.611, 0.372, 0.123).unwrap()
}

fn flat2(u: &Mat2<f64>) -> Vec<Complex<f64>> {
    u.iter().flatten().copied().collect()
}

fn flat4(u: &Mat4<f64>) -> Vec<Complex<f64>> {
    u.iter().flatten().copied().collect()
}

const W: [f64; 3] = [0.611, 0.372, 0.123];
const E: [f64; 3] = [0.517, 0.291, -0.071];

// The C functions version, error_kind and error_kind_name are C only; the Rust forms are VERSION and Error.
// not here: version: the constant VERSION is pinned instead
// not here: error_kind: C only, the enum Error is pinned instead
// not here: error_kind_name: C only, Error::to_string is pinned instead
// not here: batch_kernel: names the kernel in use, it differs by processor
// not here: force_scalar_kernel: a switch with no result
fn complex_calls() -> Vec<(&'static str, String)> {
    pins! {
        Complex::new(0.3, -1.7);
        Complex::<f64>::real(0.37);
        Complex::<f64>::zero();
        Complex::<f64>::one();
        Complex::new(0.3, -1.7).conj();
        Complex::new(0.3, -1.7).norm_sqr();
        Complex::new(0.3, -1.7).abs();
        Complex::new(0.3, -1.7).scale(1.37);
        Complex::new(0.3, -1.7).is_finite();
        Complex::new(0.3, -1.7).arg();
        Complex::<f64>::cis(0.73);
        Complex::new(0.3, -1.7).mul_i();
        Error::NoValue { reason: "x" }.to_string();
        VERSION;
    }
    .to_vec()
}

fn gate_calls() -> Vec<(&'static str, String)> {
    pins! {
        rx(0.731);
        ry(1.913);
        rz(-2.377);
        u3(0.731, 1.137, -0.419);
        canonical_gate(0.611, 0.372, 0.123);
        kron(&u2(), &v2());
        rxx(0.731);
        ryy(1.913);
        rzz(-2.377);
        cphase(0.911);
        fsim(0.537, 0.771);
        controlled(&u2());
        frobenius_distance(2, &flat2(&u2()), &flat2(&v2()));
        frobenius_distance(4, &flat4(&g4()), &flat4(&h4()));
        phase_invariant_distance(2, &flat2(&u2()), &flat2(&v2()));
        phase_invariant_distance(4, &flat4(&g4()), &flat4(&c4()));
        diamond_distance_from_phases(&[0.31, -1.17, 0.73]);
        diamond_distance_one_qubit(&u2(), &v2());
        trace_overlap(2, &flat2(&u2()), &flat2(&v2()));
        trace_overlap(4, &flat4(&g4()), &flat4(&c4()));
        unitarity_defect(2, &flat2(&u2()));
        unitarity_defect(4, &flat4(&h4()));
    }
    .to_vec()
}

fn angle_calls() -> Vec<(&'static str, String)> {
    pins! {
        zyz_angles(&u2());
        u3_angles(&v2());
        zsx_angles(&u2());
        psx_angles(&v2());
        zxz_angles(&u2());
        xyx_angles(&v2());
        xzx_angles(&u2());
        yzy_angles(&v2());
        process_fidelity(2, &flat2(&u2()), &flat2(&v2()));
        process_fidelity(4, &flat4(&g4()), &flat4(&c4()));
        average_gate_fidelity(2, &flat2(&u2()), &flat2(&v2()));
        average_gate_fidelity(4, &flat4(&g4()), &flat4(&c4()));
        average_gate_infidelity(2, &flat2(&u2()), &flat2(&v2()));
        average_gate_infidelity(4, &flat4(&g4()), &flat4(&c4()));
        canonical_overlap(W, E);
        canonical_process_fidelity(W, E);
        canonical_average_gate_infidelity(W, E);
        makhlin_invariants(&g4());
        makhlin_invariants(&c4());
        makhlin_from_weyl(W);
        entangling_power(&g4());
        entangling_power_from_weyl(W);
        locally_equivalent(&c4(), &h4(), 1e-9);
        locally_equivalent(&c4(), &c4(), 1e-9);
    }
    .to_vec()
}

fn weyl_calls() -> Vec<(&'static str, String)> {
    pins! {
        kak_decompose(&g4());
        kak_decompose(&c4());
        three_cnot_angles(W);
        three_cnot_circuit([0.411, -0.272, 1.103]);
        synthesize(&g4());
        kron_factor(&h4());
        operator_schmidt_from_weyl(W);
        operator_entanglement_from_weyl(W);
        operator_entanglement(&g4());
        special_unitary(&g4());
        magic_basis(&g4());
        from_magic_basis(&g4());
        symmetric_unitary_eigen(&magic_basis(&c4()).unwrap());
        weyl_chamber([0.31, -1.17, 0.73, 0.13]);
        weyl_coordinates(&g4());
        weyl_coordinates(&h4());
        mirror_weyl_coordinates(&g4());
        mirror_from_weyl(W);
        cnot_count(&g4(), 1e-9);
        cnot_count_from_weyl(W, 1e-9);
        is_perfect_entangler(W);
        is_perfect_entangler(E);
    }
    .to_vec()
}

fn batch_calls() -> Vec<(&'static str, String)> {
    let u: Vec<Complex<f64>> = [flat2(&u2()), flat2(&v2())].concat();
    let v: Vec<Complex<f64>> = [flat2(&v2()), flat2(&u2())].concat();
    pins! {
        with(&[Ok(0.0); 2], |out| frobenius_distance_batch(2, &u, &v, out));
        with(&[Ok(Complex::zero()); 2], |out| trace_overlap_batch(2, &u, &v, out));
        with(&[Ok([[Complex::zero(); 4]; 4]); 2], |out| kron_batch(&[u2(), v2()], &[v2(), u2()], out));
        with(&[Ok(0.0); 2], |out| frobenius_distance_batch(2, &u, &v[..4], out));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        complex_calls(),
        gate_calls(),
        angle_calls(),
        weyl_calls(),
        batch_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
