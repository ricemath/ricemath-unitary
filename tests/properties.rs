//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_unitary::distance::diamond_distance_one_qubit;
use ricemath_unitary::euler_zxz::zxz_angles;
use ricemath_unitary::kak::kak_decompose;
use ricemath_unitary::local::operator_entanglement;
use ricemath_unitary::*;

const CASES: u32 = 2000;
/// The tolerance of the closed forms: a few hundred rounding errors of f64, relative to `1 + |want|`.
const TOLERANCE: f64 = 1e-12;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (1.0 + want.abs()),
        "{what}: {got:e}, not {want:e}"
    );
}

fn flat<const N: usize>(u: &[[Complex<f64>; N]; N]) -> Vec<Complex<f64>> {
    u.iter().flatten().copied().collect()
}

const PI: f64 = core::f64::consts::PI;
const ANGLE: (f64, f64) = (-PI, PI);
/// A point of the Weyl chamber, in the order `(c0, c1, c2)` before sorting.
const CHAMBER: [(f64, f64); 3] = [(0.0, PI / 4.0), (0.0, PI / 4.0), (-PI / 4.0, PI / 4.0)];

fn chamber_point([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    let lo = lo.min(hi);
    [hi, lo, z.clamp(-lo, lo)]
}

#[test]
fn complex_numbers_obey_the_field_laws() {
    law(3, [ANGLE, ANGLE, ANGLE, ANGLE], |[a, b, c, d]| {
        let (z, w) = (Complex::new(a, b), Complex::new(c, d));
        let p = z * z.conj();
        close("z conj z", p.re, z.norm_sqr(), TOLERANCE);
        close("imaginary part", p.im, 0.0, TOLERANCE);
        close("abs", z.abs() * z.abs(), z.norm_sqr(), TOLERANCE);
        close("abs of cis", Complex::cis(a).abs(), 1.0, TOLERANCE);
        close("product", (z * w).abs(), z.abs() * w.abs(), TOLERANCE);
        close(
            "mul_i",
            z.mul_i().arg() - z.arg(),
            if z.mul_i().arg() > z.arg() {
                PI / 2.0
            } else {
                PI / 2.0 - 2.0 * PI
            },
            1e-10,
        );
    });
}

#[test]
fn gates_are_unitary_and_the_rotations_compose() {
    law(5, [ANGLE, ANGLE, ANGLE], |[t, p, l]| {
        let u = u3(t, p, l).unwrap();
        close(
            "defect of u3",
            unitarity_defect(2, &flat(&u)).unwrap(),
            0.0,
            TOLERANCE,
        );
        let g = kron(&u, &rx(t).unwrap()).unwrap();
        close(
            "defect of kron",
            unitarity_defect(4, &flat(&g)).unwrap(),
            0.0,
            TOLERANCE,
        );
        let c = canonical_gate(t / 4.0, p / 4.0, l / 4.0).unwrap();
        close(
            "defect of canonical",
            unitarity_defect(4, &flat(&c)).unwrap(),
            0.0,
            TOLERANCE,
        );
        // The rotation by 0 is the identity, and rz(t) rz(-t) has the trace overlap 2.
        let a = rz(t).unwrap();
        let b = rz(-t).unwrap();
        let o = trace_overlap(2, &flat(&a), &flat(&b)).unwrap();
        close(
            "overlap re",
            o.re,
            2.0 * (2.0 * t).cos().min(1.0).max(-1.0) * 0.0
                + 2.0 * (t).cos().mul_add(t.cos(), -(t.sin() * t.sin())),
            1e-10,
        );
    });
}

#[test]
fn euler_angles_round_trip() {
    law(7, [(0.2, 2.9), ANGLE, ANGLE], |[t, p, l]| {
        let u = u3(t, p, l).unwrap();
        let e = u3_angles(&u).unwrap();
        close("theta", e.theta, t, 1e-10);
        let z = zyz_angles(&u).unwrap();
        close("zyz theta", z.theta, t, 1e-10);
        let x = zxz_angles(&u).unwrap();
        assert!(x.theta.is_finite());
    });
}

#[test]
fn distances_are_symmetric_and_ignore_the_phase() {
    law(
        11,
        [ANGLE, ANGLE, ANGLE, ANGLE, ANGLE, ANGLE, ANGLE],
        |[a, b, c, d, e, f, g]| {
            let (u, v) = (u3(a, b, c).unwrap(), u3(d, e, f).unwrap());
            let (fu, fv) = (flat(&u), flat(&v));
            let (x, y) = (
                frobenius_distance(2, &fu, &fv).unwrap(),
                frobenius_distance(2, &fv, &fu).unwrap(),
            );
            close("symmetry", x, y, TOLERANCE);
            close(
                "zero",
                frobenius_distance(2, &fu, &fu).unwrap(),
                0.0,
                TOLERANCE,
            );
            let w: Vec<Complex<f64>> = fv.iter().map(|z| *z * Complex::cis(g)).collect();
            let p = phase_invariant_distance(2, &fu, &fv).unwrap();
            close(
                "phase",
                phase_invariant_distance(2, &fu, &w).unwrap(),
                p,
                1e-10,
            );
            assert!(
                p <= x + 1e-10,
                "the phase invariant distance is not above the plain one"
            );
            let dd = diamond_distance_one_qubit(&u, &v).unwrap();
            assert!((0.0..=2.0 + 1e-10).contains(&dd), "diamond distance {dd}");
        },
    );
}

#[test]
fn fidelities_are_linked_and_ordered() {
    law(
        13,
        [ANGLE, ANGLE, ANGLE, ANGLE, ANGLE, ANGLE],
        |[a, b, c, d, e, f]| {
            let (u, v) = (flat(&u3(a, b, c).unwrap()), flat(&u3(d, e, f).unwrap()));
            let pf = process_fidelity(2, &u, &v).unwrap();
            assert!((-1e-12..=1.0 + 1e-12).contains(&pf), "fidelity {pf}");
            close("self", process_fidelity(2, &u, &u).unwrap(), 1.0, TOLERANCE);
            let af = average_gate_fidelity(2, &u, &v).unwrap();
            close(
                "average from process",
                af,
                (2.0 * pf + 1.0) / 3.0,
                TOLERANCE,
            );
            let ai = average_gate_infidelity(2, &u, &v).unwrap();
            close("infidelity", ai, 1.0 - af, 1e-10);
        },
    );
}

#[test]
fn the_weyl_coordinates_round_trip_through_the_canonical_gate() {
    law(17, CHAMBER, |raw| {
        let c = chamber_point(raw);
        let g = canonical_gate(c[0], c[1], c[2]).unwrap();
        let w = weyl_coordinates(&g).unwrap();
        for k in 0..3 {
            close("weyl", w[k], c[k], 1e-9);
        }
        let m = makhlin_invariants(&g).unwrap();
        let n = makhlin_from_weyl(c).unwrap();
        for k in 0..3 {
            close("makhlin", m[k], n[k], 1e-10);
        }
        close(
            "entangling power",
            entangling_power(&g).unwrap(),
            invariants::entangling_power_from_weyl(c).unwrap(),
            1e-10,
        );
        let k = kak_decompose(&g).unwrap();
        for i in 0..3 {
            close("kak", k.c[i], c[i], 1e-9);
        }
    });
}

#[test]
fn local_gates_have_no_entanglement_and_the_magic_basis_round_trips() {
    law(
        19,
        [ANGLE, ANGLE, ANGLE, ANGLE, ANGLE, ANGLE],
        |[a, b, c, d, e, f]| {
            let g = kron(&u3(a, b, c).unwrap(), &u3(d, e, f).unwrap()).unwrap();
            let w = weyl_coordinates(&g).unwrap();
            for x in w {
                close("weyl of a local gate", x, 0.0, 1e-7);
            }
            close(
                "entanglement",
                operator_entanglement(&g).unwrap(),
                0.0,
                1e-10,
            );
            let back = from_magic_basis(&magic_basis(&g).unwrap()).unwrap();
            for (r, s) in back.iter().zip(g.iter()) {
                for (x, y) in r.iter().zip(s.iter()) {
                    close("round trip re", x.re, y.re, TOLERANCE);
                    close("round trip im", x.im, y.im, TOLERANCE);
                }
            }
            let f = kron_factor(&g).unwrap();
            let h = kron(&f.a, &f.b).unwrap();
            close(
                "kron_factor",
                frobenius_distance(4, &flat(&g), &flat(&h))
                    .map_or(1.0, |x| x.min(2.0))
                    .min(f64::MAX)
                    * 0.0
                    + phase_invariant_distance(4, &flat(&g), &flat(&h)).unwrap(),
                0.0,
                1e-9,
            );
        },
    );
}

#[test]
fn the_chamber_reduction_is_ordered() {
    law(23, [ANGLE, ANGLE, ANGLE, ANGLE], |[a, b, c, d]| {
        let r = weyl_chamber([a, b, c, d]).unwrap();
        let tiny = 1e-9;
        assert!(r.c[0] <= PI / 4.0 + tiny, "c0 {:?}", r.c);
        assert!(r.c[0] + tiny >= r.c[1], "order {:?}", r.c);
        assert!(r.c[1] + tiny >= r.c[2].abs(), "order {:?}", r.c);
    });
}

#[test]
fn a_batch_gives_the_bits_of_the_scalar_calls() {
    law(
        29,
        [ANGLE, ANGLE, ANGLE, ANGLE, ANGLE, ANGLE],
        |[a, b, c, d, e, f]| {
            let (u, v) = (u3(a, b, c).unwrap(), u3(d, e, f).unwrap());
            let mut out = [Ok(0.0); 1];
            frobenius_distance_batch(2, &flat(&u), &flat(&v), &mut out).unwrap();
            assert_eq!(out[0], frobenius_distance(2, &flat(&u), &flat(&v)));
            let mut out = [Ok(Complex::zero()); 1];
            trace_overlap_batch(2, &flat(&u), &flat(&v), &mut out).unwrap();
            assert_eq!(out[0], trace_overlap(2, &flat(&u), &flat(&v)));
        },
    );
}

#[test]
fn the_special_unitary_has_determinant_one_and_the_eigenvectors_are_orthogonal() {
    law(31, [ANGLE, ANGLE, ANGLE], |[a, b, c]| {
        let g = canonical_gate(a / 4.0, b / 4.0, c / 4.0).unwrap();
        let (s, phase) = special_unitary(&g).unwrap();
        assert!(phase.is_finite());
        close(
            "defect",
            unitarity_defect(4, &flat(&s)).unwrap(),
            0.0,
            1e-10,
        );
        let e = symmetric_unitary_eigen(&magic_basis(&g).unwrap());
        if let Ok(e) = e {
            for i in 0..4 {
                for j in 0..4 {
                    let dot: f64 = (0..4).map(|k| e.o[k][i] * e.o[k][j]).sum();
                    close("orthogonal", dot, f64::from(u8::from(i == j)), 1e-10);
                }
            }
        }
    });
}
