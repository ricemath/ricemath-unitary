//! Concurrent C calls must reproduce the output bits and caller-owned details of a sequential run.
#[cfg(test)]
mod common {
    use ricemath_unitary_capi::*;

    #[derive(Debug, PartialEq)]
    struct Snapshot {
        code: i32,
        bits: Vec<u64>,
        detail: Vec<u64>,
    }
    fn dirty() -> RmUnitaryErrorDetail {
        RmUnitaryErrorDetail {
            code: -1,
            set: 99,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 7.0,
            found_value: 8.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn snapshot(code: i32, bits: Vec<u64>, d: &RmUnitaryErrorDetail) -> Snapshot {
        let mut detail = vec![
            u64::from_ne_bytes(i64::from(d.code).to_ne_bytes()),
            u64::from(d.set),
            d.expected,
            d.found,
            d.index,
            d.expected_value.to_bits(),
            d.found_value.to_bits(),
        ];
        detail.extend(
            d.field
                .iter()
                .chain(&d.reason)
                .map(|c| u64::from(c.to_ne_bytes()[0])),
        );
        Snapshot { code, bits, detail }
    }
    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        case: &'a str,
        dim: usize,
        args: Vec<f64>,
        wide: bool,
    }
    fn rows(text: &str, wide: bool) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().expect("header").split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).expect("column");
        lines
            .filter_map(|line| {
                let f: Vec<_> = line.split('\t').collect();
                let function = f[col("function")];
                if !["kak_decompose", "process_fidelity", "kron_factor"].contains(&function) {
                    return None;
                }
                let ints = f[col("ints")];
                Some(Row {
                    function,
                    case: f[col("case")],
                    dim: if ints == "-" {
                        0
                    } else {
                        ints.parse().expect("dimension")
                    },
                    args: f[col("args")]
                        .split(';')
                        .filter(|s| *s != "-")
                        .map(|s| s.parse().expect("number"))
                        .collect(),
                    wide,
                })
            })
            .collect()
    }
    macro_rules! precision {
        ($name:ident, $t:ty, $kak:ident, $process:ident, $local:ident) => {
            fn $name(r: &Row<'_>) -> Snapshot {
                let a: Vec<$t> = r
                    .args
                    .iter()
                    .map(|v| <$t as ricemath_unitary::Float>::from_f64(*v))
                    .collect();
                let cm = |a: &[$t]| {
                    a.chunks_exact(2)
                        .map(|p| RmUnitaryComplex { re: p[0], im: p[1] })
                        .collect::<Vec<_>>()
                };
                let bits = |a: &[$t]| a.iter().map(|v| u64::from(v.to_bits())).collect::<Vec<_>>();
                let flat = |m: RmUnitaryMat2<$t>| {
                    m.m.iter()
                        .flatten()
                        .flat_map(|z| [z.re, z.im])
                        .collect::<Vec<_>>()
                };
                let zero = RmUnitaryComplex { re: 0.0, im: 0.0 };
                let m2 = RmUnitaryMat2 { m: [[zero; 2]; 2] };
                let mut d = dirty();
                if r.function == "process_fidelity" {
                    let (u, v) = a.split_at((2 * r.dim * r.dim).min(a.len()));
                    let (u, v) = (cm(u), cm(v));
                    let mut out: $t = 0.0;
                    // SAFETY: live slices (non-null even when empty) and disjoint local outputs.
                    let code = unsafe {
                        $process(
                            r.dim,
                            u.as_ptr(),
                            u.len(),
                            v.as_ptr(),
                            v.len(),
                            &mut out,
                            &mut d,
                        )
                    };
                    snapshot(code, bits(&[out]), &d)
                } else {
                    let values = cm(&a);
                    let u = RmUnitaryMat4 {
                        m: core::array::from_fn(|i| core::array::from_fn(|j| values[4 * i + j])),
                    };
                    if r.function == "kak_decompose" {
                        let mut out = RmUnitaryKakDecomposition {
                            phase: 0.0,
                            a0: m2,
                            a1: m2,
                            c: [0.0; 3],
                            b0: m2,
                            b1: m2,
                        };
                        // SAFETY: live input and disjoint local outputs.
                        let code = unsafe { $kak(&u, &mut out, &mut d) };
                        snapshot(
                            code,
                            bits(
                                &[
                                    vec![out.phase],
                                    flat(out.a0),
                                    flat(out.a1),
                                    out.c.to_vec(),
                                    flat(out.b0),
                                    flat(out.b1),
                                ]
                                .concat(),
                            ),
                            &d,
                        )
                    } else {
                        let mut out = RmUnitaryLocalFactors {
                            phase: 0.0,
                            a: m2,
                            b: m2,
                        };
                        // SAFETY: live input and disjoint local outputs.
                        let code = unsafe { $local(&u, &mut out, &mut d) };
                        snapshot(
                            code,
                            bits(&[vec![out.phase], flat(out.a), flat(out.b)].concat()),
                            &d,
                        )
                    }
                }
            }
        };
    }
    precision!(
        wide,
        f64,
        rm_unitary_kak_decompose,
        rm_unitary_process_fidelity,
        rm_unitary_kron_factor
    );
    precision!(
        narrow,
        f32,
        rm_unitary_kak_decompose_f32,
        rm_unitary_process_fidelity_f32,
        rm_unitary_kron_factor_f32
    );
    fn call(r: &Row<'_>) -> Snapshot {
        if r.wide { wide(r) } else { narrow(r) }
    }
    #[test]
    fn four_threads_match_sequential_rows() {
        let rows: Vec<_> = rows(include_str!("../../tests/fixtures/values.tsv"), true)
            .into_iter()
            .chain(rows(
                include_str!("../../tests/fixtures/values_f32.tsv"),
                false,
            ))
            .collect();
        let expected: Vec<_> = rows.iter().map(call).collect();
        assert!(expected.iter().any(|s| s.code == 2));
        for code in [257, 513, 1025] {
            assert!(expected.iter().any(|s| s.code == code));
        }
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (rows, expected) = (&rows, &expected);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (start + offset) % rows.len();
                            assert_eq!(
                                call(&rows[i]),
                                expected[i],
                                "row {i}: {} {} wide={}",
                                rows[i].function,
                                rows[i].case,
                                rows[i].wide
                            );
                        }
                    }
                });
            }
        });
        println!("{} rows, 4 threads, 3 rounds", rows.len());
    }
}
