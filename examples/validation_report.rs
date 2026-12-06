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

fn arg<T: Copy + Default>(a: &[T], index: usize) -> T {
    a.get(index).copied().unwrap_or_default()
}

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, io::Result<common::Report>)> {
    first::<T>()
        .into_iter()
        .chain(second::<T>())
        .chain(third::<T>())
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

fn write_type<T: Float>(out: &mut impl Write, name: &str) -> io::Result<()> {
    let table = common::Table::read::<T>()?;
    let cf = table.col("function")?;
    let ck = table.col("k")?;
    writeln!(out, "  \"{name}\": {{")?;
    for (index, (function, report)) in reports::<T>().enumerate() {
        let report = report?;
        let k = table
            .rows
            .iter()
            .filter(|row| row.get(cf).is_some_and(|f| f == function))
            .filter_map(|row| row.get(ck))
            .filter(|field| field.as_str() != "-")
            .map(|field| field.parse::<f64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(io::Error::other)?
            .into_iter()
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
            let name = if T::MANTISSA_DIGITS == 53 {
                "values.tsv"
            } else {
                "values_f32.tsv"
            };
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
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

    pub(super) fn replay<T: Float, F: Fn(&str, &[usize], &[T]) -> Result<Vec<T>, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let table = Table::read::<T>()?;
        let cf = table.col("function")?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        for row in &table.rows {
            if field(row, cf)? != function {
                continue;
            }
            report.rows += 1;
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
