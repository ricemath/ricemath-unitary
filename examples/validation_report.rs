//! Replays all public functions and prints the deterministic release validation report.

use std::io::{self, Write};
use std::panic::catch_unwind;
use std::process::ExitCode;

use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::euler_zxz::{xyx_angles, xzx_angles, yzy_angles};
use ricemath_unitary::euler_zyz::{psx_angles, zsx_angles};
use ricemath_unitary::fidelity::{
    canonical_average_gate_infidelity, canonical_overlap, canonical_process_fidelity,
};
use ricemath_unitary::gates::{controlled, fsim, rxx, ryy, rzz};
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
use ricemath_unitary::{
    Float, average_gate_fidelity, average_gate_infidelity, canonical_gate, frobenius_distance,
    from_magic_basis, kak_decompose, kron, kron_factor, magic_basis, makhlin_from_weyl,
    makhlin_invariants, phase_invariant_distance, process_fidelity, rx, ry, rz, special_unitary,
    symmetric_unitary_eigen, trace_overlap, u3, u3_angles, unitarity_defect, weyl_chamber,
    weyl_coordinates, zxz_angles, zyz_angles,
};

fn arg<T: Copy + Default>(a: &[T], index: usize) -> T {
    a.get(index).copied().unwrap_or_default()
}

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, io::Result<common::Report>)> {
    first::<T>()
        .into_iter()
        .chain(second::<T>())
        .chain(third::<T>())
        .chain(fourth::<T>())
        .chain(fifth::<T>())
        .chain(sixth::<T>())
        .chain(seventh::<T>())
}

fn first<T: Float>() -> [(&'static str, io::Result<common::Report>); 9] {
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
                kron(&common::m2(x)?, &common::m2(y)?).map(|m| common::flat4(&m))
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

fn second<T: Float>() -> [(&'static str, io::Result<common::Report>); 9] {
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

fn third<T: Float>() -> [(&'static str, io::Result<common::Report>); 8] {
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
                u3_angles(&common::m2(a)?).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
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
                zxz_angles(&common::m2(a)?).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
            }),
        ),
        (
            "zyz_angles",
            common::replay::<T, _>("zyz_angles", |_, _, a| {
                zyz_angles(&common::m2(a)?).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
            }),
        ),
    ]
}

use common::{Opt, XMode};

type Entry = (&'static str, io::Result<common::Report>);

fn w3<T: Float>(a: &[T]) -> [T; 3] {
    [arg(a, 0), arg(a, 1), arg(a, 2)]
}

fn rest<T: Float>(a: &[T], n: usize) -> Vec<T> {
    a.get(n..).unwrap_or_default().to_vec()
}

fn one<T>(v: T) -> Vec<T> {
    vec![v]
}

fn phases<T: Float>(e: ricemath_unitary::EulerAngles<T>) -> Vec<T> {
    vec![e.theta, e.phi, e.lambda, e.phase]
}

fn flag<T: Float>(b: bool) -> Vec<T> {
    vec![if b { T::ONE } else { T::ZERO }]
}

fn fourth<T: Float>() -> Vec<Entry> {
    let all = Opt::new();
    let first_x = Opt::new().x(XMode::First);
    let no_x = Opt::new().x(XMode::Skip);
    vec![
        (
            "diamond_distance_from_phases",
            common::replay_data::<T, _>("diamond", "diamond_distance_from_phases", all, |a, _| {
                diamond_distance_from_phases(a).map(one)
            }),
        ),
        (
            "diamond_distance_one_qubit",
            common::replay_data::<T, _>("diamond", "diamond_distance_one_qubit", all, |a, _| {
                diamond_distance_one_qubit(&common::m2(a)?, &common::m2(&rest(a, 8))?).map(one)
            }),
        ),
        (
            "xyx_angles",
            common::replay_data::<T, _>("euler_other", "xyx_angles", first_x, |a, _| {
                xyx_angles(&common::m2(a)?).map(phases)
            }),
        ),
        (
            "xzx_angles",
            common::replay_data::<T, _>("euler_other", "xzx_angles", first_x, |a, _| {
                xzx_angles(&common::m2(a)?).map(phases)
            }),
        ),
        (
            "yzy_angles",
            common::replay_data::<T, _>("euler_other", "yzy_angles", first_x, |a, _| {
                yzy_angles(&common::m2(a)?).map(phases)
            }),
        ),
        (
            "psx_angles",
            common::replay_data::<T, _>("euler_sx", "psx_angles", no_x, |a, _| {
                psx_angles(&common::m2(a)?).map(|v| v.to_vec())
            }),
        ),
        (
            "zsx_angles",
            common::replay_data::<T, _>("euler_sx", "zsx_angles", no_x, |a, _| {
                zsx_angles(&common::m2(a)?).map(|v| v.to_vec())
            }),
        ),
    ]
}

fn fifth<T: Float>() -> Vec<Entry> {
    let all = Opt::new();
    vec![
        (
            "canonical_average_gate_infidelity",
            common::replay_data::<T, _>(
                "canonical_fidelity",
                "canonical_average_gate_infidelity",
                Opt::new().sel(3, 1),
                |a, _| canonical_average_gate_infidelity(w3(a), w3(&rest(a, 3))).map(one),
            ),
        ),
        (
            "canonical_overlap",
            common::replay_data::<T, _>(
                "canonical_fidelity",
                "canonical_overlap",
                Opt::new().sel(0, 2),
                |a, _| canonical_overlap(w3(a), w3(&rest(a, 3))).map(|z| vec![z.re, z.im]),
            ),
        ),
        (
            "canonical_process_fidelity",
            common::replay_data::<T, _>(
                "canonical_fidelity",
                "canonical_process_fidelity",
                Opt::new().sel(2, 1),
                |a, _| canonical_process_fidelity(w3(a), w3(&rest(a, 3))).map(one),
            ),
        ),
        (
            "controlled",
            common::replay_data::<T, _>("gates2", "controlled", all, |a, _| {
                controlled(&common::m2(a)?).map(|m| common::flat4(&m))
            }),
        ),
        (
            "fsim",
            common::replay_data::<T, _>("gates2", "fsim", all, |a, _| {
                fsim(arg(a, 0), arg(a, 1)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "rxx",
            common::replay_data::<T, _>("gates2", "rxx", all, |a, _| {
                rxx(arg(a, 0)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "ryy",
            common::replay_data::<T, _>("gates2", "ryy", all, |a, _| {
                ryy(arg(a, 0)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "rzz",
            common::replay_data::<T, _>("gates2", "rzz", all, |a, _| {
                rzz(arg(a, 0)).map(|m| common::flat4(&m))
            }),
        ),
    ]
}

fn sixth<T: Float>() -> Vec<Entry> {
    let all = Opt::new();
    let exact = Opt::exact();
    vec![
        (
            "entangling_power",
            common::replay_data::<T, _>("ent_power", "entangling_power", all, |a, _| {
                entangling_power(&common::m4(a)).map(one)
            }),
        ),
        (
            "entangling_power_from_weyl",
            common::replay_data::<T, _>("ent_power", "entangling_power_from_weyl", all, |a, _| {
                entangling_power_from_weyl(w3(a)).map(one)
            }),
        ),
        (
            "locally_equivalent",
            common::replay_data::<T, _>("ent_power", "locally_equivalent", exact, |a, _| {
                locally_equivalent(&common::m4(a), &common::m4(&rest(a, 32)), arg(a, 64)).map(flag)
            }),
        ),
        (
            "synthesize",
            common::replay_data::<T, _>("synthesis", "synthesize", all, |a, _| {
                synthesize(&common::m4(a)).map(|m| common::flat4(&m))
            }),
        ),
        (
            "three_cnot_angles",
            common::replay_data::<T, _>("synthesis", "three_cnot_angles", all, |a, _| {
                three_cnot_angles(w3(a)).map(|v| v.to_vec())
            }),
        ),
        (
            "three_cnot_circuit",
            common::replay_data::<T, _>("synthesis", "three_cnot_circuit", all, |a, _| {
                three_cnot_circuit(w3(a)).map(|m| common::flat4(&m))
            }),
        ),
    ]
}

fn seventh<T: Float>() -> Vec<Entry> {
    let all = Opt::new();
    let exact = Opt::exact();
    vec![
        (
            "operator_entanglement",
            common::replay_data::<T, _>(
                "operator_schmidt",
                "operator_entanglement",
                all,
                |a, _| operator_entanglement(&common::m4(a)).map(one),
            ),
        ),
        (
            "operator_entanglement_from_weyl",
            common::replay_data::<T, _>(
                "operator_schmidt",
                "operator_entanglement_from_weyl",
                all,
                |a, _| operator_entanglement_from_weyl(w3(a)).map(one),
            ),
        ),
        (
            "operator_schmidt_from_weyl",
            common::replay_data::<T, _>(
                "operator_schmidt",
                "operator_schmidt_from_weyl",
                all,
                |a, _| operator_schmidt_from_weyl(w3(a)).map(|v| v.to_vec()),
            ),
        ),
        (
            "cnot_count",
            common::replay_data::<T, _>("weyl_class", "cnot_count", exact, |a, tol| {
                cnot_count(&common::m4(a), tol).map(|n| one(T::from_f64(f64::from(n))))
            }),
        ),
        (
            "cnot_count_from_weyl",
            common::replay_data::<T, _>("weyl_class", "cnot_count_from_weyl", exact, |a, tol| {
                cnot_count_from_weyl(w3(a), tol).map(|n| one(T::from_f64(f64::from(n))))
            }),
        ),
        (
            "is_perfect_entangler",
            common::replay_data::<T, _>("weyl_class", "is_perfect_entangler", exact, |a, _| {
                is_perfect_entangler(w3(a)).map(flag)
            }),
        ),
        (
            "mirror_from_weyl",
            common::replay_data::<T, _>("weyl_mirror", "mirror_from_weyl", all, |a, _| {
                mirror_from_weyl(w3(a)).map(|v| v.to_vec())
            }),
        ),
        (
            "mirror_weyl_coordinates",
            common::replay_data::<T, _>("weyl_mirror", "mirror_weyl_coordinates", all, |a, _| {
                mirror_weyl_coordinates(&common::m4(a)).map(|v| v.to_vec())
            }),
        ),
    ]
}

fn write_type<T: Float>(out: &mut impl Write, name: &str) -> io::Result<()> {
    writeln!(out, "  \"{name}\": {{")?;
    let mut all: Vec<_> = reports::<T>().collect();
    all.sort_by_key(|(function, _)| *function);
    let last = all.len().saturating_sub(1);
    for (index, (function, report)) in all.into_iter().enumerate() {
        let report = report?;
        let comma = if index < last { "," } else { "" };
        writeln!(
            out,
            "    \"{function}\": {{\"error_rows\": {}, \"k\": {:.3}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}{comma}",
            report.error_rows, report.k, report.rows, report.worst, report.x_rows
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

// The report uses only these replay helpers; the shared test module also contains
// property-test helpers and test-only diagnostics.
mod common {
    use std::io::{self, Write};

    use ricemath_unitary::{Complex, Error, Float, Mat2, Mat4};

    pub(super) struct Table {
        name: String,
        columns: Vec<String>,
        pub(super) rows: Vec<Vec<String>>,
    }

    impl Table {
        pub(super) fn read<T: Float>() -> io::Result<Self> {
            Self::open::<T>("tests/fixtures", "values")
        }

        pub(super) fn open<T: Float>(dir: &str, stem: &str) -> io::Result<Self> {
            let name = if T::MANTISSA_DIGITS == 53 {
                format!("{stem}.tsv")
            } else {
                format!("{stem}_f32.tsv")
            };
            let name = name.as_str();
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(dir)
                .join(name);
            let text = std::fs::read_to_string(path)?;
            let mut lines = text.lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or_else(|| io::Error::other(format!("{name}: no column line")))?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows = lines
                .map(|line| {
                    let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                    if fields.len() != columns.len() {
                        return Err(io::Error::other(format!("{name}: bad row {line:?}")));
                    }
                    Ok(fields)
                })
                .collect::<io::Result<_>>()?;
            Ok(Self {
                name: name.to_string(),
                columns,
                rows,
            })
        }

        pub(super) fn col(&self, column: &str) -> io::Result<usize> {
            self.columns
                .iter()
                .position(|value| value == column)
                .ok_or_else(|| io::Error::other(format!("{}: no column {column}", self.name)))
        }
    }

    fn field(row: &[String], index: usize) -> io::Result<&str> {
        row.get(index)
            .map(String::as_str)
            .ok_or_else(|| io::Error::other("missing fixture field"))
    }

    fn num(value: &str) -> io::Result<f64> {
        value.parse().map_err(io::Error::other)
    }

    fn numbers<T: core::str::FromStr>(value: &str) -> io::Result<Vec<T>>
    where
        T::Err: core::fmt::Display,
    {
        if value == "-" {
            return Ok(Vec::new());
        }
        value
            .split(';')
            .map(|part| {
                part.parse()
                    .map_err(|error: T::Err| io::Error::other(error.to_string()))
            })
            .collect()
    }

    pub(super) fn cm<T: Float>(values: &[T]) -> Vec<Complex<T>> {
        values
            .chunks_exact(2)
            .filter_map(|pair| match pair {
                [re, im] => Some(Complex::new(*re, *im)),
                _ => None,
            })
            .collect()
    }

    pub(super) fn split<T>(values: &[T], n: usize) -> (&[T], &[T]) {
        values.split_at(n.min(values.len()))
    }

    pub(super) fn m2<T: Float>(values: &[T]) -> Result<Mat2<T>, Error> {
        match cm(values).as_slice() {
            [a, b, c, d, ..] => Ok([[*a, *b], [*c, *d]]),
            _ => Err(Error::InvalidInput {
                name: "fixture",
                reason: "expected four complex entries",
            }),
        }
    }

    pub(super) fn m4<T: Float>(values: &[T]) -> Mat4<T> {
        let mut matrix = [[Complex::zero(); 4]; 4];
        for (entry, value) in matrix.iter_mut().flatten().zip(cm(values)) {
            *entry = value;
        }
        matrix
    }

    pub(super) fn flat2<T: Float>(matrix: &Mat2<T>) -> Vec<T> {
        matrix
            .iter()
            .flatten()
            .flat_map(|value| [value.re, value.im])
            .collect()
    }

    pub(super) fn flat4<T: Float>(matrix: &Mat4<T>) -> Vec<T> {
        matrix
            .iter()
            .flatten()
            .flat_map(|value| [value.re, value.im])
            .collect()
    }

    #[derive(Debug, Default)]
    pub(super) struct Report {
        pub(super) rows: usize,
        pub(super) error_rows: usize,
        pub(super) x_rows: usize,
        pub(super) worst: f64,
        pub(super) k: f64,
    }

    fn within(error: f64, bound: f64) -> bool {
        error <= bound
    }

    fn max_diff(a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() {
            return f64::INFINITY;
        }
        a.iter()
            .zip(b)
            .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
    }

    fn check_values<T: Float>(
        table: &Table,
        row: &[String],
        got: Result<Vec<T>, Error>,
        at: &str,
        report: &mut Report,
        failures: &mut Vec<String>,
    ) -> io::Result<()> {
        let o = numbers::<f64>(field(row, table.col("o")?)?)?;
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                return Ok(());
            }
        };
        let unit = T::EPSILON.to_f64() * num(field(row, table.col("scale")?)?)?;
        let bound = num(field(row, table.col("k")?)?)? * unit;
        let err = max_diff(&y, &o);
        report.worst = report.worst.max(err / unit);
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                y.len(),
                o.len()
            ));
        }
        let x = field(row, table.col("x")?)?;
        if x != "-" {
            let x = numbers::<f64>(x)?;
            report.x_rows += 1;
            if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
            }
        }
        Ok(())
    }

    /// The largest k of a `k` field (`-` is none; `;` separates several values).
    fn max_k(value: &str) -> io::Result<f64> {
        numbers::<f64>(value).map(|v| v.into_iter().fold(0.0_f64, f64::max))
    }

    #[derive(Clone, Copy)]
    pub(super) enum XMode {
        /// Compare the whole value list with the x list.
        All,
        /// Compare only the first value with the single x value.
        First,
        /// The x column is not a value of the function: do not use it.
        Skip,
    }

    #[derive(Clone, Copy)]
    pub(super) struct Opt {
        exact: bool,
        x: XMode,
        sel: Option<(usize, usize)>,
    }

    impl Opt {
        pub(super) fn new() -> Self {
            Self {
                exact: false,
                x: XMode::All,
                sel: None,
            }
        }

        /// Exact rows (counts and flags): the bound is zero and x is not used.
        pub(super) fn exact() -> Self {
            Self {
                exact: true,
                x: XMode::Skip,
                sel: None,
            }
        }

        pub(super) fn x(mut self, x: XMode) -> Self {
            self.x = x;
            self
        }

        /// Use only `len` values from `start` of the o, x, scale and k lists.
        pub(super) fn sel(mut self, start: usize, len: usize) -> Self {
            self.sel = Some((start, len));
            self
        }
    }

    fn pick(list: &[f64], i: usize) -> f64 {
        list.get(i).or(list.first()).copied().unwrap_or(1.0)
    }

    fn check_error<T>(error: &str, got: &Result<Vec<T>, Error>) -> bool {
        match error.strip_prefix("InvalidInput:") {
            Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
            None => matches!(got, Err(Error::NoValue { .. })),
        }
    }

    /// The o, x, scale and k lists of one row, cut to the selected values.
    struct Lists {
        o: Vec<f64>,
        scale: Vec<f64>,
        k: Vec<f64>,
        x: Option<Vec<f64>>,
    }

    impl Lists {
        fn read(table: &Table, row: &[String], opt: Opt) -> io::Result<Self> {
            let cut = |v: Vec<f64>| match opt.sel {
                Some((start, len)) if v.len() > 1 => {
                    v.into_iter().skip(start).take(len).collect::<Vec<_>>()
                }
                _ => v,
            };
            let get = |name: &str| -> io::Result<Vec<f64>> {
                Ok(cut(numbers::<f64>(field(row, table.col(name)?)?)?))
            };
            let x = if field(row, table.col("x")?)? == "-" || matches!(opt.x, XMode::Skip) {
                None
            } else {
                Some(get("x")?)
            };
            Ok(Self {
                o: get("o")?,
                scale: get("scale")?,
                k: get("k")?,
                x,
            })
        }
    }

    /// Route O and route X of one value row; failures are added to `failures`.
    fn check_lists(
        y: &[f64],
        lists: &Lists,
        (opt, eps): (Opt, f64),
        at: &str,
        (report, failures): (&mut Report, &mut Vec<String>),
    ) {
        let o = &lists.o;
        if y.len() != o.len() {
            failures.push(format!("{at}: {} values, oracle {}", y.len(), o.len()));
            return;
        }
        let unit = |i: usize| eps * pick(&lists.scale, i);
        let bound = |i: usize| {
            if opt.exact {
                0.0
            } else {
                pick(&lists.k, i) * unit(i)
            }
        };
        for (i, (a, b)) in y.iter().zip(o).enumerate() {
            let err = (a - b).abs();
            if !opt.exact {
                report.worst = report.worst.max(err / unit(i));
            }
            if !within(err, bound(i)) {
                failures.push(format!(
                    "{at}: route O: error {err:e}, bound {:e}",
                    bound(i)
                ));
            }
        }
        let Some(x) = &lists.x else { return };
        report.x_rows += 1;
        let per_value = lists.k.len() > 1;
        let cross = if x.len() == o.len() {
            max_diff(x, o)
        } else {
            f64::INFINITY
        };
        let compared = if matches!(opt.x, XMode::First) {
            1
        } else {
            y.len()
        };
        for i in 0..compared {
            let (yi, xi, oi) = (pick(y, i), pick(x, i), pick(o, i));
            let extra = if matches!(opt.x, XMode::First) || per_value {
                (oi - xi).abs()
            } else {
                cross
            };
            if !within((yi - xi).abs(), bound(i) + extra) {
                failures.push(format!("{at}: route X: error {:e}", (yi - xi).abs()));
            }
        }
    }

    /// Replays the rows of one function of `tests/data/<stem>.tsv` (or the f32 twin) by the rules
    /// of the header: route O `|y-o| <= k eps scale`, route X `|y-x| <= bound + |o-x|`.
    pub(super) fn replay_data<T: Float, F: Fn(&[T], T) -> Result<Vec<T>, Error>>(
        stem: &str,
        function: &str,
        opt: Opt,
        f: F,
    ) -> io::Result<Report> {
        let table = Table::open::<T>("tests/data", stem)?;
        let (cf, ca, ce) = (
            table.col("function")?,
            table.col("args")?,
            table.col("error")?,
        );
        let (ck, ct) = (table.col("k")?, table.col("tol").ok());
        let mut report = Report::default();
        let mut failures = Vec::new();
        for row in table
            .rows
            .iter()
            .filter(|r| r.get(cf).is_some_and(|v| v == function))
        {
            report.rows += 1;
            report.k = report.k.max(max_k(field(row, ck)?)?);
            let a: Vec<T> = numbers::<f64>(field(row, ca)?)?
                .into_iter()
                .map(T::from_f64)
                .collect();
            let tol = match ct.map(|c| field(row, c)).transpose()? {
                Some(t) if t != "-" => T::from_f64(num(t)?),
                _ => T::ZERO,
            };
            let at = format!("{} {function} args={}", table.name, field(row, ca)?);
            let got = f(&a, tol);
            let error = field(row, ce)?;
            if error != "-" {
                report.error_rows += 1;
                if !check_error(error, &got) {
                    failures.push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            match got {
                Ok(y) => {
                    let y: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
                    let lists = Lists::read(&table, row, opt)?;
                    let eps = T::EPSILON.to_f64();
                    check_lists(&y, &lists, (opt, eps), &at, (&mut report, &mut failures));
                }
                Err(err) => failures.push(format!("{at}: expected a value, got {err:?}")),
            }
        }
        if report.rows == 0 {
            return Err(io::Error::other(format!(
                "{}: no rows of {function}",
                table.name
            )));
        }
        if !failures.is_empty() {
            return Err(io::Error::other(format!(
                "{}: {} failed rows:\n{}",
                table.name,
                failures.len(),
                failures.join("\n")
            )));
        }
        writeln!(io::stderr().lock(), "{} {function}: {report:?}", table.name)?;
        Ok(report)
    }

    pub(super) fn replay<T: Float, F: Fn(&str, &[usize], &[T]) -> Result<Vec<T>, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let table = Table::read::<T>()?;
        let cf = table.col("function")?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        let ck = table.col("k")?;
        for row in &table.rows {
            if field(row, cf)? != function {
                continue;
            }
            report.rows += 1;
            report.k = report.k.max(max_k(field(row, ck)?)?);
            let a: Vec<T> = numbers::<f64>(field(row, table.col("args")?)?)?
                .into_iter()
                .map(T::from_f64)
                .collect();
            let variant = field(row, table.col("variant")?)?;
            let ints = field(row, table.col("ints")?)?;
            let case = field(row, table.col("case")?)?;
            let at = format!(
                "{} {function} variant={variant} case={case} ints={ints}",
                table.name
            );
            let got = f(variant, &numbers::<usize>(ints)?, &a);
            let error = field(row, table.col("error")?)?;
            if error == "-" {
                check_values(&table, row, got, &at, &mut report, &mut failures)?;
            } else {
                report.error_rows += 1;
                let ok = match error.strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => matches!(got, Err(Error::NoValue { .. })),
                };
                if !ok {
                    failures.push(format!("{at}: expected {error}, got {got:?}"));
                }
            }
        }
        if report.rows == 0 {
            return Err(io::Error::other(format!(
                "{}: no rows of {function}",
                table.name
            )));
        }
        if !failures.is_empty() {
            return Err(io::Error::other(format!(
                "{}: {} failed rows:\n{}",
                table.name,
                failures.len(),
                failures.join("\n")
            )));
        }
        writeln!(io::stderr().lock(), "{} {function}: {report:?}", table.name)?;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::{common, write_type};

    #[test]
    fn report_matches_checked_in_bytes() -> std::io::Result<()> {
        let mut out = Vec::new();
        out.extend_from_slice(b"{\n");
        write_type::<f32>(&mut out, "f32")?;
        out.extend_from_slice(b",\n");
        write_type::<f64>(&mut out, "f64")?;
        out.extend_from_slice(b"\n}\n");
        assert_eq!(out, include_bytes!("../docs/validation-report.json"));
        Ok(())
    }

    #[test]
    fn replay_rejects_wrong_values_and_missing_function() {
        assert!(common::replay::<f64, _>("rx", |_, _, _| Ok(Vec::new())).is_err());
        assert!(common::replay::<f32, _>("missing_function", |_, _, _| Ok(Vec::new())).is_err());
    }

    #[test]
    fn short_matrix_is_an_error() {
        assert!(common::m2::<f64>(&[]).is_err());
        assert!(common::m2(&[0.0_f32; 7]).is_err());
    }
}
