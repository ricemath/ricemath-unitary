//! Native dispatcher/C comparison and bit stream for the Node fixture replay.
use core::ffi::c_char;
use ricemath_unitary::Float;
use ricemath_unitary_capi::{
    self as capi, RmUnitaryChamberMove, RmUnitaryChamberReduction, RmUnitaryComplex,
    RmUnitaryErrorDetail, RmUnitaryEulerAngles, RmUnitaryKakDecomposition, RmUnitaryLocalFactors,
    RmUnitaryMat2, RmUnitaryMat4, RmUnitarySymmetricEigen,
};
use ricemath_unitary_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
trait Value: Sized {
    fn read(a: &mut impl Iterator<Item = f64>) -> Self;
    fn flat(&self) -> Vec<f64>;
}
macro_rules! real {
    ($($t:ty),*) => { $(impl Value for $t {
        fn read(a: &mut impl Iterator<Item = f64>) -> Self { Self::from_f64(a.next().unwrap_or(0.0)) }
        fn flat(&self) -> Vec<f64> { vec![self.to_f64()] }
    })* };
}
real!(f64, f32);
impl<V: Value, const N: usize> Value for [V; N] {
    fn read(a: &mut impl Iterator<Item = f64>) -> Self {
        core::array::from_fn(|_| V::read(a))
    }
    fn flat(&self) -> Vec<f64> {
        self.iter().flat_map(Value::flat).collect()
    }
}
macro_rules! fields {
    ($name:ident; $($f:ident),*) => { impl<T: Value> Value for $name<T> {
        fn read(a: &mut impl Iterator<Item = f64>) -> Self { Self { $($f: Value::read(a),)* } }
        fn flat(&self) -> Vec<f64> { [$(self.$f.flat(),)*].concat() }
    } };
}
fields!(RmUnitaryComplex; re, im);
fields!(RmUnitaryMat2; m);
fields!(RmUnitaryMat4; m);
fields!(RmUnitaryEulerAngles; theta, phi, lambda, phase);
fields!(RmUnitarySymmetricEigen; phases, o);
fields!(RmUnitaryLocalFactors; phase, a, b);
fields!(RmUnitaryKakDecomposition; phase, a0, a1, c, b0, b1);
fields!(RmUnitaryChamberReduction; theta, raw, c, moves, count);
macro_rules! integer_value {
    ($ty:ty, $zero:expr, $v:ident => $flat:expr) => {
        impl Value for $ty {
            fn read(_: &mut impl Iterator<Item = f64>) -> Self {
                $zero
            }
            fn flat(&self) -> Vec<f64> {
                let $v = self;
                $flat
            }
        }
    };
}
integer_value!(RmUnitaryChamberMove, Self { kind: 0, a: 0, b: 0 }, v => [v.kind, v.a, v.b].map(f64::from).to_vec());
integer_value!(u32, 0, v => vec![f64::from(*v)]);
fn empty<V: Value>() -> V {
    V::read(&mut core::iter::empty())
}
macro_rules! input {
    (scalar, $v:ident) => {
        $v
    };
    (pointer, $v:ident) => {
        core::ptr::from_ref(&$v).cast()
    };
}
macro_rules! fixed {
    ($f:ident, $t:ty, $args:ident, $detail:ident; $($v:ident: $kind:ident: $ty:ty),* => $out:ty) => {{
        let mut a = $args.iter().copied();
        $(let $v: $ty = Value::read(&mut a);)*
        let mut out: $out = empty();
        // SAFETY: inputs are live typed objects; output and detail are disjoint writable objects.
        let code = unsafe { capi::$f($(input!($kind, $v),)* (&raw mut out).cast(), $detail) };
        (code, out.flat())
    }};
}
macro_rules! slice {
    ($f:ident, $t:ty, $args:ident, $d:ident, $detail:ident, $out:ty $(, $two:ident)?) => {{
        let split = (2 * $d * $d).min($args.len());
        let (u, v) = $args.split_at(split);
        let read = |a: &[f64]| a.chunks_exact(2).map(|p| RmUnitaryComplex::<$t>::read(&mut p.iter().copied())).collect::<Vec<_>>();
        let (u, _v) = (read(u), read(v));
        let mut out: $out = empty();
        // SAFETY: vectors have live aligned entries (including empty slices), outputs are disjoint.
        let code = unsafe { capi::$f($d, u.as_ptr(), u.len(), $({ let _ = stringify!($two); _v.as_ptr() }, _v.len(),)? (&raw mut out).cast(), $detail) };
        (code, out.flat())
    }};
}
macro_rules! precision {
    ($fn:ident, $t:ty; $f0:ident, $f1:ident, $f2:ident, $f3:ident, $f4:ident, $f5:ident, $f6:ident, $f7:ident, $f8:ident, $f9:ident, $f10:ident, $f11:ident, $f12:ident, $f13:ident, $f14:ident, $f15:ident, $f16:ident, $f17:ident, $f18:ident, $f19:ident, $f20:ident, $f21:ident, $f22:ident, $f23:ident, $f24:ident, $f25:ident) => {
        fn $fn(id: usize, args: &[f64], d: usize) -> (i32, Vec<f64>, RmUnitaryErrorDetail) {
            type T = $t;
            let mut detail = RmUnitaryErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
                expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
            let (code, out) = { let detail = &mut detail;
            match id {
                0 => slice!($f0, T, args, d, detail, T, two),
                1 => slice!($f1, T, args, d, detail, T, two),
                2 => fixed!($f2, T, args, detail; a: scalar: T, b: scalar: T, c: scalar: T => RmUnitaryMat4<T>),
                3 => slice!($f3, T, args, d, detail, T, two),
                4 => fixed!($f4, T, args, detail; a: pointer: RmUnitaryMat4<T> => RmUnitaryMat4<T>),
                5 => fixed!($f5, T, args, detail; a: pointer: RmUnitaryMat4<T> => RmUnitaryKakDecomposition<T>),
                6 => fixed!($f6, T, args, detail; a: pointer: RmUnitaryMat2<T>, b: pointer: RmUnitaryMat2<T> => RmUnitaryMat4<T>),
                7 => fixed!($f7, T, args, detail; a: pointer: RmUnitaryMat4<T> => RmUnitaryLocalFactors<T>),
                8 => fixed!($f8, T, args, detail; a: pointer: RmUnitaryMat4<T> => RmUnitaryMat4<T>),
                9 => fixed!($f9, T, args, detail; a: pointer: [T; 3] => [T; 3]),
                10 => fixed!($f10, T, args, detail; a: pointer: RmUnitaryMat4<T> => [T; 3]),
                11 => slice!($f11, T, args, d, detail, T, two),
                12 => slice!($f12, T, args, d, detail, T, two),
                13 => fixed!($f13, T, args, detail; a: scalar: T => RmUnitaryMat2<T>),
                14 => fixed!($f14, T, args, detail; a: scalar: T => RmUnitaryMat2<T>),
                15 => fixed!($f15, T, args, detail; a: scalar: T => RmUnitaryMat2<T>),
                16 => {
                    let u = RmUnitaryMat4::<T>::read(&mut args.iter().copied());
                    let (mut x, mut g): (RmUnitaryMat4<T>, T) = (empty(), empty());
                    // SAFETY: live matrix input and disjoint typed outputs and detail.
                    let code = unsafe { capi::$f16(&raw const u, &raw mut x, &raw mut g, detail) };
                    (code, [x.flat(), g.flat()].concat())
                },
                17 => fixed!($f17, T, args, detail; a: pointer: RmUnitaryMat4<T> => RmUnitarySymmetricEigen<T>),
                18 => slice!($f18, T, args, d, detail, RmUnitaryComplex<T>, two),
                19 => fixed!($f19, T, args, detail; a: scalar: T, b: scalar: T, c: scalar: T => RmUnitaryMat2<T>),
                20 => fixed!($f20, T, args, detail; a: pointer: RmUnitaryMat2<T> => RmUnitaryEulerAngles<T>),
                21 => slice!($f21, T, args, d, detail, T),
                22 => fixed!($f22, T, args, detail; a: pointer: [T; 4] => RmUnitaryChamberReduction<T>),
                23 => fixed!($f23, T, args, detail; a: pointer: RmUnitaryMat4<T> => [T; 3]),
                24 => fixed!($f24, T, args, detail; a: pointer: RmUnitaryMat2<T> => RmUnitaryEulerAngles<T>),
                25 => fixed!($f25, T, args, detail; a: pointer: RmUnitaryMat2<T> => RmUnitaryEulerAngles<T>),
                _ => (100, Vec::new()),
            } };
            (code, out, detail)
        }
    };
}
precision!(c64, f64; rm_unitary_average_gate_fidelity, rm_unitary_average_gate_infidelity, rm_unitary_canonical_gate, rm_unitary_frobenius_distance, rm_unitary_from_magic_basis, rm_unitary_kak_decompose, rm_unitary_kron, rm_unitary_kron_factor, rm_unitary_magic_basis, rm_unitary_makhlin_from_weyl, rm_unitary_makhlin_invariants, rm_unitary_phase_invariant_distance, rm_unitary_process_fidelity, rm_unitary_rx, rm_unitary_ry, rm_unitary_rz, rm_unitary_special_unitary, rm_unitary_symmetric_unitary_eigen, rm_unitary_trace_overlap, rm_unitary_u3, rm_unitary_u3_angles, rm_unitary_unitarity_defect, rm_unitary_weyl_chamber, rm_unitary_weyl_coordinates, rm_unitary_zxz_angles, rm_unitary_zyz_angles);
precision!(c32, f32; rm_unitary_average_gate_fidelity_f32, rm_unitary_average_gate_infidelity_f32, rm_unitary_canonical_gate_f32, rm_unitary_frobenius_distance_f32, rm_unitary_from_magic_basis_f32, rm_unitary_kak_decompose_f32, rm_unitary_kron_f32, rm_unitary_kron_factor_f32, rm_unitary_magic_basis_f32, rm_unitary_makhlin_from_weyl_f32, rm_unitary_makhlin_invariants_f32, rm_unitary_phase_invariant_distance_f32, rm_unitary_process_fidelity_f32, rm_unitary_rx_f32, rm_unitary_ry_f32, rm_unitary_rz_f32, rm_unitary_special_unitary_f32, rm_unitary_symmetric_unitary_eigen_f32, rm_unitary_trace_overlap_f32, rm_unitary_u3_f32, rm_unitary_u3_angles_f32, rm_unitary_unitarity_defect_f32, rm_unitary_weyl_chamber_f32, rm_unitary_weyl_coordinates_f32, rm_unitary_zxz_angles_f32, rm_unitary_zyz_angles_f32);
fn hex(a: &[f64]) -> String {
    a.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn field(detail: &RmUnitaryErrorDetail) -> String {
    detail
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c_char::to_ne_bytes(*c)[0]))
        .collect()
}
fn arguments(row: &[&str], ac: usize, ic: usize) -> Result<(Vec<f64>, u16)> {
    let args = row.get(ac).ok_or("missing args")?;
    let args = args
        .split(';')
        .filter(|s| *s != "-")
        .map(str::parse::<f64>)
        .collect::<core::result::Result<_, _>>()?;
    let ints = row.get(ic).ok_or("missing ints")?;
    let d = ints.split(';').find(|s| *s != "-").unwrap_or("0").parse()?;
    Ok((args, d))
}
fn native<T: Float>(id: usize, input: &[f64], out: &mut Vec<f64>) -> Result<(i32, String)> {
    match call::<T>(u32::try_from(id)?, input, out) {
        Ok(()) => Ok((0, String::new())),
        Err(Fault::Core(e, names)) => {
            let detail = capi::fault_of(&e, names).detail();
            Ok((detail.code, field(&detail)))
        }
        Err(Fault::BadCall(reason)) => Err(format!("bad call: {reason}").into()),
    }
}
type CCall = fn(usize, &[f64], usize) -> (i32, Vec<f64>, RmUnitaryErrorDetail);
fn replay<T: Float>(file: &str, text: &str, c: CCall) -> Result<usize> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let (_, header) = lines.next().ok_or("missing columns")?;
    let columns: Vec<_> = header.split('\t').collect();
    let col = |name| {
        columns
            .iter()
            .position(|s| *s == name)
            .ok_or("missing column")
    };
    let (fc, ic, ac) = (col("function")?, col("ints")?, col("args")?);
    let (mut count, mut failed) = (0, false);
    for (line, text) in lines {
        let row: Vec<_> = text.split('\t').collect();
        let name = row.get(fc).ok_or("missing function")?;
        let id = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .ok_or("unknown function")?;
        let (args, d) = arguments(&row, ac, ic)?;
        let mut input = args.clone();
        if matches!(id, 0 | 1 | 3 | 11 | 12 | 18 | 21) {
            let u_len = (2 * usize::from(d) * usize::from(d)).min(args.len()) / 2;
            if id == 21 {
                input.truncate(2 * u_len);
            }
            input.splice(0..0, [f64::from(d), f64::from(u16::try_from(u_len)?)]);
        }
        let mut out = Vec::new();
        let row_id = format!("{file}:{}", line + 1);
        let (code, error_field) = match native::<T>(id, &input, &mut out) {
            Ok(value) => value,
            Err(error) => {
                writeln!(io::stderr(), "{row_id} {name}: {error}")?;
                failed = true;
                continue;
            }
        };
        let (cc, co, cd) = c(id, &args, usize::from(d));
        if code != cc
            || (code == 0 && hex(&out) != hex(&co))
            || (code != 0 && error_field != field(&cd))
        {
            writeln!(
                io::stderr(),
                "{row_id} {name}: dispatcher differs from C ({code}/{cc})"
            )?;
            failed = true;
        }
        let precision = format!("f{}", size_of::<T>() * 8);
        let input = hex(&input);
        let result = if code == 0 { hex(&out) } else { "-".into() };
        let field = if error_field.is_empty() {
            "-"
        } else {
            &error_field
        };
        writeln!(
            io::stdout(),
            "R\t{precision}\t{name}\t{row_id}\t{input}\t{code}\t{result}\t{field}"
        )?;
        count += 1;
    }
    if count != 369 || failed {
        return Err(format!("{file}: {count} rows; failed={failed}").into());
    }
    Ok(count)
}
const EXTENDED_NAMES: &[&str] = &[
    "xyx_angles",
    "xzx_angles",
    "yzy_angles",
    "zsx_angles",
    "psx_angles",
    "rxx",
    "ryy",
    "rzz",
    "cphase",
    "fsim",
    "controlled",
    "entangling_power_from_weyl",
    "entangling_power",
    "locally_equivalent",
    "operator_schmidt_from_weyl",
    "operator_entanglement_from_weyl",
    "operator_entanglement",
    "diamond_distance_from_phases",
    "diamond_distance_one_qubit",
    "canonical_overlap",
    "canonical_process_fidelity",
    "canonical_average_gate_infidelity",
    "three_cnot_angles",
    "three_cnot_circuit",
    "synthesize",
    "mirror_weyl_coordinates",
    "mirror_from_weyl",
    "cnot_count_from_weyl",
    "cnot_count",
    "is_perfect_entangler",
];
fn extended() -> Result<()> {
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|s| s != "tsv") {
            continue;
        }
        let file = path.file_name().ok_or("filename")?.to_str().ok_or("utf8")?;
        let text = std::fs::read_to_string(&path)?;
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().ok_or("header")?.1.split('\t').collect();
        let fc = columns
            .iter()
            .position(|s| *s == "function")
            .ok_or("function")?;
        let ac = columns.iter().position(|s| *s == "args").ok_or("args")?;
        for (line, row) in lines {
            let row: Vec<_> = row.split('\t').collect();
            let name = row.get(fc).ok_or("name")?;
            let Some(id) = EXTENDED_NAMES.iter().position(|s| s == name) else {
                continue;
            };
            let mut args = row
                .get(ac)
                .ok_or("args")?
                .split(';')
                .filter(|s| *s != "-")
                .map(str::parse)
                .collect::<core::result::Result<Vec<f64>, _>>()?;
            if matches!(*name, "cnot_count" | "cnot_count_from_weyl") {
                let tc = columns.iter().position(|s| *s == "tol").ok_or("tol")?;
                args.push(row.get(tc).ok_or("tol value")?.parse()?);
            }
            let mut out = Vec::new();
            let (precision, (code, field)) = if file.contains("f32") {
                ("f32", native::<f32>(256 + id, &args, &mut out)?)
            } else {
                ("f64", native::<f64>(256 + id, &args, &mut out)?)
            };
            writeln!(
                io::stdout(),
                "R\t{precision}\t{name}\t{file}:{}\t{}\t{code}\t{}\t{}",
                line + 1,
                if args.is_empty() {
                    "-".into()
                } else {
                    hex(&args)
                },
                if code == 0 { hex(&out) } else { "-".into() },
                if field.is_empty() { "-" } else { &field }
            )?;
            count += 1;
        }
    }
    writeln!(io::stdout(), "END {count}")?;
    Ok(())
}
fn main() -> Result<()> {
    if std::env::args().any(|s| s == "--excel") {
        return extended();
    }
    let wide = include_str!("../../tests/fixtures/values.tsv");
    let narrow = include_str!("../../tests/fixtures/values_f32.tsv");
    let a = replay::<f64>("values.tsv", wide, c64);
    let b = replay::<f32>("values_f32.tsv", narrow, c32);
    writeln!(io::stdout(), "END {}", a? + b?)?;
    Ok(())
}
