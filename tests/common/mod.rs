//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, ints, args|` that returns the
//! result as a vector of reals (a complex matrix as re, im pairs in row-major order, by
//! [`flat`]): `variant` is the text of the column `variant`, `ints` the integer arguments and
//! `args` the float arguments of the row in the order of the signature. Helpers turn them into
//! the arguments: [`cm`] (re, im pairs to complex entries), [`m2`] and [`m4`] (re, im pairs to
//! a `Mat2` or `Mat4`), [`split`] (the first `n` values and the rest). Helpers for the route P
//! tests: [`mul4`], [`mul2`], [`adjoint4`], [`max_diff4`], [`defect4`], [`close`]. Examples:
//! `|_, _, a| ricemath_unitary::gates::rx(a[0]).map(|m| common::flat2(&m))`,
//! `|_, i, a| { let (u, v) = common::split(a, 2 * i[0] * i[0]); trace_overlap(i[0],
//! &common::cm(u), &common::cm(v)).map(|t| vec![t.re, t.im]) }`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them.

use std::fs;
use std::path::PathBuf;

use ricemath_unitary::{Complex, Error, Float, Mat2, Mat4};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// The numbers of a field with `;` between them (`-` is none).
pub(crate) fn nums(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(';').map(num).collect()
}

/// The integer arguments of the field `ints` (`-` is none).
pub(crate) fn ints(field: &str) -> Vec<usize> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("bad integer {v:?}: {e}"))
        })
        .collect()
}

/// The float arguments of the field `args`, rounded to `T` (exact: every argument is an f32
/// value).
pub(crate) fn args<T: Float>(field: &str) -> Vec<T> {
    nums(field).into_iter().map(T::from_f64).collect()
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Complex entries from re, im pairs (a last odd value is dropped).
pub(crate) fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

/// Re, im pairs of complex entries.
pub(crate) fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// The first `n` values and the rest (`n` is cut to the length).
pub(crate) fn split<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(n.min(a.len()))
}

/// `n` complex zeros (an output or work slice).
pub(crate) fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); n]
}

/// A `Mat2` from 8 re, im pairs (row-major).
pub(crate) fn m2<T: Float>(a: &[T]) -> Mat2<T> {
    let z = cm(a);
    [[z[0], z[1]], [z[2], z[3]]]
}

/// A `Mat4` from 32 re, im pairs (row-major).
pub(crate) fn m4<T: Float>(a: &[T]) -> Mat4<T> {
    let z = cm(a);
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, v) in z.iter().enumerate().take(16) {
        m[k / 4][k % 4] = *v;
    }
    m
}

/// Re, im pairs of a `Mat2`.
pub(crate) fn flat2<T: Float>(m: &Mat2<T>) -> Vec<T> {
    flat(&m.concat())
}

/// Re, im pairs of a `Mat4`.
pub(crate) fn flat4<T: Float>(m: &Mat4<T>) -> Vec<T> {
    flat(&m.concat())
}

/// The product `a b` of two `Mat2`.
pub(crate) fn mul2<T: Float>(a: &Mat2<T>, b: &Mat2<T>) -> Mat2<T> {
    let mut m = [[Complex::zero(); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                m[i][j] = m[i][j] + a[i][k] * b[k][j];
            }
        }
    }
    m
}

/// The product `a b` of two `Mat4`.
pub(crate) fn mul4<T: Float>(a: &Mat4<T>, b: &Mat4<T>) -> Mat4<T> {
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                m[i][j] = m[i][j] + a[i][k] * b[k][j];
            }
        }
    }
    m
}

/// The conjugate transpose of a `Mat4`.
pub(crate) fn adjoint4<T: Float>(a: &Mat4<T>) -> Mat4<T> {
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            m[i][j] = a[j][i].conj();
        }
    }
    m
}

/// The largest real or imaginary part, in magnitude, of `a - b`, as `f64`.
pub(crate) fn max_diff4<T: Float>(a: &Mat4<T>, b: &Mat4<T>) -> f64 {
    let mut e: f64 = 0.0;
    for i in 0..4 {
        for j in 0..4 {
            let d = a[i][j] - b[i][j];
            e = e.max(d.re.to_f64().abs()).max(d.im.to_f64().abs());
        }
    }
    e
}

/// The unitarity defect of a `Mat4` (the largest part of `U^dagger U - I`), as `f64`.
pub(crate) fn defect4<T: Float>(u: &Mat4<T>) -> f64 {
    let mut id = [[Complex::zero(); 4]; 4];
    for (k, row) in id.iter_mut().enumerate() {
        row[k] = Complex::one();
    }
    max_diff4(&mul4(&adjoint4(u), u), &id)
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The largest `|a_i - b_i|` (infinite for different lengths).
fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter()
        .zip(b)
        .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
}

/// Replays every row of `function` through `f(variant, ints, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: the result has as many values as `o`, and
///   `max_i |y_i - o_i| <= k * eps * scale`.
/// - Route X: `max_i |y_i - x_i| <= k * eps * scale + max_i |x_i - o_i|` where the row has `x`.
pub(crate) fn replay<T: Float, F: Fn(&str, &[usize], &[T]) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cv, cc, ci, ca) = (
        t.col("function"),
        t.col("variant"),
        t.col("case"),
        t.col("ints"),
        t.col("args"),
    );
    let (ce, co, cs, ck, cx) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let a = args::<T>(&r[ca]);
        let at = format!(
            "{} {function} variant={} case={} ints={}",
            t.name, r[cv], r[cc], r[ci]
        );
        let got = f(&r[cv], &ints(&r[ci]), &a);
        let error = r[ce].as_str();
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let o = nums(&r[co]);
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        let err = max_diff(&y, &o);
        report.worst = report.worst.max(err / unit);
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                y.len(),
                o.len()
            ));
        }
        if r[cx] != "-" {
            let x = nums(&r[cx]);
            report.x_rows += 1;
            if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * max(1, |b|)` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs().max(1.0),
    )
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    let t = Table::read::<f64>();
    assert!(t.rows.len() > 100);
    assert!(Table::read::<f32>().rows.len() > 100);
    assert!(within(num("1.5"), 2.0) && eps::<f32>() > eps::<f64>());
    assert_eq!(nums("-").len() + ints("-").len(), 0);
    assert_eq!(ints("2;3"), vec![2, 3]);
    assert_eq!(args::<f64>("1;2.5").len(), 2);
    let z = cm(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(z.len(), 2);
    assert_eq!(flat(&z), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(split(&[1, 2, 3], 5).0.len(), 3);
    assert_eq!(zeros::<f32>(3).len(), 3);
    let pairs: Vec<f64> = (0..32).map(f64::from).collect();
    let m = m4(&pairs);
    assert_eq!(flat4(&m), pairs);
    let s = m2(&pairs[..8]);
    assert_eq!(flat2(&s), pairs[..8].to_vec());
    assert!(close(mul2(&s, &s)[0][0].re, -8.0, 0.0));
    let id = mul4(&adjoint4(&m4(&[0.0; 32])), &m4(&[0.0; 32]));
    assert!(defect4(&id) > 0.5 && max_diff4(&m, &m) <= 0.0);
    finish("none", &[]);
    let r = replay::<f64, _>("rx", |_, _, a| {
        ricemath_unitary::gates::rx(a[0]).map(|m| flat2(&m))
    });
    assert!(r.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!(max_diff(&[1.0], &[]).is_infinite());
}
