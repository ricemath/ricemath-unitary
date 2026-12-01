//! Replays all public functions and prints the deterministic release validation report.

use std::io::{self, Write};
use std::panic::catch_unwind;
use std::process::ExitCode;

use ricemath_unitary::{
    Float, average_gate_fidelity, average_gate_infidelity, canonical_gate, frobenius_distance,
    from_magic_basis, kak_decompose, kron, kron_factor, magic_basis, makhlin_from_weyl,
    makhlin_invariants, phase_invariant_distance, process_fidelity, rx, ry, rz, special_unitary,
    symmetric_unitary_eigen, trace_overlap, u3, u3_angles, unitarity_defect, weyl_chamber,
    weyl_coordinates, zxz_angles, zyz_angles,
};

#[expect(
    dead_code,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

fn arg<T: Copy + Default>(a: &[T], index: usize) -> T {
    a.get(index).copied().unwrap_or_default()
}

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, common::Report)> {
    first::<T>()
        .into_iter()
        .chain(second::<T>())
        .chain(third::<T>())
}

fn first<T: Float>() -> [(&'static str, common::Report); 9] {
    [
        (
            "average_gate_fidelity",
            common::replay::<T, _>("average_gate_fidelity", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                average_gate_fidelity(arg(i, 0), &common::cm(u), &common::cm(v)).map(|x| vec![x])
            }),
        ),
        (
            "average_gate_infidelity",
            common::replay::<T, _>("average_gate_infidelity", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                average_gate_infidelity(arg(i, 0), &common::cm(u), &common::cm(v)).map(|x| vec![x])
            }),
        ),
        (
            "canonical_gate",
            common::replay::<T, _>("canonical_gate", |_, _, a| {
                canonical_gate(arg(a, 0), arg(a, 1), arg(a, 2)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "frobenius_distance",
            common::replay::<T, _>("frobenius_distance", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                frobenius_distance(arg(i, 0), &common::cm(u), &common::cm(v)).map(|x| vec![x])
            }),
        ),
        (
            "from_magic_basis",
            common::replay::<T, _>("from_magic_basis", |_, _, a| {
                from_magic_basis(&common::m4(a)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "kak_decompose",
            common::replay::<T, _>("kak_decompose", |_, _, a| {
                kak_decompose(&common::m4(a)).map(|k| k.c.to_vec())
            }),
        ),
        (
            "kron",
            common::replay::<T, _>("kron", |_, _, a| {
                let (x, y) = common::split(a, 8);
                kron(&common::m2(x), &common::m2(y)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "kron_factor",
            common::replay::<T, _>("kron_factor", |_, _, a| {
                kron_factor(&common::m4(a)).map(|f| {
                    let [[a, b], _] = f.a;
                    let [[c, d], _] = f.b;
                    vec![a.abs(), b.abs(), c.abs(), d.abs()]
                })
            }),
        ),
        (
            "magic_basis",
            common::replay::<T, _>("magic_basis", |_, _, a| {
                magic_basis(&common::m4(a)).map(|m| common::flat4(&m))
            }),
        ),
    ]
}

fn second<T: Float>() -> [(&'static str, common::Report); 9] {
    [
        (
            "makhlin_from_weyl",
            common::replay::<T, _>("makhlin_from_weyl", |_, _, a| {
                makhlin_from_weyl([arg(a, 0), arg(a, 1), arg(a, 2)]).map(|g| g.to_vec())
            }),
        ),
        (
            "makhlin_invariants",
            common::replay::<T, _>("makhlin_invariants", |_, _, a| {
                makhlin_invariants(&common::m4(a)).map(|g| g.to_vec())
            }),
        ),
        (
            "phase_invariant_distance",
            common::replay::<T, _>("phase_invariant_distance", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                phase_invariant_distance(arg(i, 0), &common::cm(u), &common::cm(v)).map(|x| vec![x])
            }),
        ),
        (
            "process_fidelity",
            common::replay::<T, _>("process_fidelity", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                process_fidelity(arg(i, 0), &common::cm(u), &common::cm(v)).map(|x| vec![x])
            }),
        ),
        (
            "rx",
            common::replay::<T, _>("rx", |_, _, a| rx(arg(a, 0)).map(|m| common::flat2(&m))),
        ),
        (
            "ry",
            common::replay::<T, _>("ry", |_, _, a| ry(arg(a, 0)).map(|m| common::flat2(&m))),
        ),
        (
            "rz",
            common::replay::<T, _>("rz", |_, _, a| rz(arg(a, 0)).map(|m| common::flat2(&m))),
        ),
        (
            "special_unitary",
            common::replay::<T, _>("special_unitary", |_, _, a| {
                special_unitary(&common::m4(a)).map(|(x, g)| {
                    let mut v = common::flat4(&x);
                    v.push(g);
                    v
                })
            }),
        ),
        (
            "symmetric_unitary_eigen",
            common::replay::<T, _>("symmetric_unitary_eigen", |_, _, a| {
                symmetric_unitary_eigen(&common::m4(a)).map(|e| e.phases.to_vec())
            }),
        ),
    ]
}

fn third<T: Float>() -> [(&'static str, common::Report); 8] {
    [
        (
            "trace_overlap",
            common::replay::<T, _>("trace_overlap", |_, i, a| {
                let (u, v) = common::split(a, 2 * arg(i, 0) * arg(i, 0));
                trace_overlap(arg(i, 0), &common::cm(u), &common::cm(v)).map(|t| vec![t.re, t.im])
            }),
        ),
        (
            "u3",
            common::replay::<T, _>("u3", |_, _, a| {
                u3(arg(a, 0), arg(a, 1), arg(a, 2)).map(|m| common::flat2(&m))
            }),
        ),
        (
            "u3_angles",
            common::replay::<T, _>("u3_angles", |_, _, a| {
                u3_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
            }),
        ),
        (
            "unitarity_defect",
            common::replay::<T, _>("unitarity_defect", |_, i, a| {
                unitarity_defect(arg(i, 0), &common::cm(a)).map(|v| vec![v])
            }),
        ),
        (
            "weyl_chamber",
            common::replay::<T, _>("weyl_chamber", |_, _, a| {
                weyl_chamber([arg(a, 0), arg(a, 1), arg(a, 2), arg(a, 3)]).map(|c| c.c.to_vec())
            }),
        ),
        (
            "weyl_coordinates",
            common::replay::<T, _>("weyl_coordinates", |_, _, a| {
                weyl_coordinates(&common::m4(a)).map(|c| c.to_vec())
            }),
        ),
        (
            "zxz_angles",
            common::replay::<T, _>("zxz_angles", |_, _, a| {
                zxz_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
            }),
        ),
        (
            "zyz_angles",
            common::replay::<T, _>("zyz_angles", |_, _, a| {
                zyz_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
            }),
        ),
    ]
}

fn write_type<T: Float>(out: &mut impl Write, name: &str) -> io::Result<()> {
    let table = common::Table::read::<T>();
    let cf = table.col("function");
    let ck = table.col("k");
    writeln!(out, "  \"{name}\": {{")?;
    for (index, (function, report)) in reports::<T>().enumerate() {
        let k = table
            .rows
            .iter()
            .filter(|row| row.get(cf).is_some_and(|f| f == function))
            .filter_map(|row| row.get(ck))
            .filter(|field| field.as_str() != "-")
            .map(|field| common::num(field))
            .fold(0.0_f64, f64::max);
        let comma = if index < 25 { "," } else { "" };
        writeln!(
            out,
            "    \"{function}\": {{\"error_rows\": {}, \"k\": {k:.3}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}{comma}",
            report.error_rows, report.rows, report.worst, report.x_rows
        )?;
    }
    write!(out, "  }}")
}

fn run() -> io::Result<()> {
    // Buffer until every row passes, so a failed run cannot produce a partial report.
    let mut out = Vec::new();
    writeln!(out, "{{")?;
    write_type::<f32>(&mut out, "f32")?;
    writeln!(out, ",")?;
    write_type::<f64>(&mut out, "f64")?;
    writeln!(out, "\n}}")?;
    io::stdout().lock().write_all(&out)
}

fn main() -> ExitCode {
    match catch_unwind(run) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
