//! The Weyl chamber coordinates from the phases of `U_B^T U_B`, with the list of reduction
//! steps.
//!
//! The specification is in spec/chamber.yaml and the tests are in tests/chamber.rs.
//! The modules weyl and kak call [`weyl_chamber`] with the phases of [`symmetric_unitary_eigen`](crate::symunitary).
//!
//! For `u` in `SU(4)` and `U_B` its matrix in the magic basis, `U_B^T U_B` has the
//! eigenvalues `e^(2 i t_k)`, and `u` is locally equivalent to `Can(a, b, c)` with
//! `a = (t0 + t1)/2`, `b = (t1 + t3)/2`, `c = (t0 + t3)/2` (module doc of `special`). The
//! steps below change the coordinates to the Weyl chamber `pi/4 >= a >= b >= |c|`. Each step
//! is a gate identity with local operators (`P x P` is the Kronecker product; `V = v x v`):
//!
//! - `Shift { axis, k }` (`x -> x - k pi/2`): `Can(old) = Can(new) (i P x P)^k` with
//!   `P = X, Y, Z` for the axis 0, 1, 2.
//! - `Swap { i, j }`: `Can(old) = V Can(new) V^dagger` with `v = Rz(pi/2)` for `(0, 1)`,
//!   `v = Ry(pi/2)` for `(0, 2)`, `v = Rx(pi/2)` for `(1, 2)`.
//! - `Flip { i, j }`: `Can(old) = W Can(new) W^dagger` with `W = (i P) x I`, `P = Z` for
//!   `(0, 1)`, `P = Y` for `(0, 2)`, `P = X` for `(1, 2)`.
//!
//! `tests/chamber.rs` proves each identity with the gate functions of the seed.
//!
//! Method (design point C8 of `PLAN.md`; `tools/oracle/mirror.py` follows it):
//!
//! 1. `t_k = phases[k] * 1/2`. `S = ((t0 + t1) + t2) + t3`. While `S > pi/2`: the first
//!    largest `t_k` (lowest index on ties) gets `- pi`, then `S` again. While `S < -pi/2`:
//!    the first smallest `t_k` gets `+ pi`, then `S` again. Then `|S| > 2^-10` is
//!    [`Error::InvalidInput`] `"phases"` (the phases are not those of a matrix of
//!    determinant 1).
//! 2. `raw = ((t0 + t1) * 1/2, (t1 + t3) * 1/2, (t0 + t3) * 1/2)`.
//! 3. For each axis in order: while `x > pi/4`: `x = x - pi/2`, `k = k + 1`; while
//!    `x <= -pi/4`: `x = x + pi/2`, `k = k - 1`; a `Shift` step when `k != 0`.
//! 4. Order by magnitude, largest first, with three compare steps: `(0, 1)`, `(1, 2)`,
//!    `(0, 1)`; a `Swap` when `|c_i| < |c_j|` (strict).
//! 5. If `c0 < 0`: `Flip { 0, 2 }`. If `c1 < 0`: `Flip { 1, 2 }`.
//! 6. Snap (design point C8): if `c0 >= pi/4 - 2^12 eps` and `c2 < 0`: `Shift { 0, 1 }`
//!    (`c0 = c0 - pi/2`) and `Flip { 0, 2 }`. On the face `c0 = pi/4` the points `c2` and
//!    `-c2` are the same gate class; the snap makes the sign of `c2` stable near that face.
//!    After it `c0` can be above `pi/4` by at most `2^12 eps`.

use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::types::{ChamberMove, ChamberReduction, MAX_MOVES};

/// A list of steps with its length.
struct Moves {
    list: [ChamberMove; MAX_MOVES],
    count: usize,
}

impl Moves {
    fn push(&mut self, m: ChamberMove) {
        if let Some(x) = self.list.get_mut(self.count) {
            *x = m;
            self.count += 1;
        }
    }
}

/// Entry `i` of a small array (0 when out of range).
fn get<T: Float, const N: usize>(a: &[T; N], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

/// Sets entry `i` of a small array (no effect when out of range).
fn set<T: Float, const N: usize>(a: &mut [T; N], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// `((t0 + t1) + t2) + t3`.
fn sum4<T: Float>(t: &[T; 4]) -> T {
    t.iter().fold(T::ZERO, |s, &x| s + x)
}

/// The index of the first largest (`largest = true`) or first smallest entry.
fn extreme<T: Float>(t: &[T; 4], largest: bool) -> usize {
    let mut k = 0;
    for i in 1..4 {
        let better = if largest {
            get(t, i) > get(t, k)
        } else {
            get(t, i) < get(t, k)
        };
        if better {
            k = i;
        }
    }
    k
}

/// The largest number of `pi` steps that step 1 may take (see the limit in the doc of
/// [`weyl_chamber`]).
const MAX_ADJUST_STEPS: u32 = 4096;

/// The number of `pi` steps that step 1 takes for a half sum `s` (one division and a
/// rounding up; 0 when `|s|` is at most `pi/2`). NaN or infinite when `s` is not finite.
fn adjust_steps<T: Float>(s: T) -> T {
    let a = s.abs();
    if a > T::FRAC_PI_2 {
        -((T::FRAC_PI_2 - a) / T::PI).floor()
    } else {
        T::ZERO
    }
}

/// Step 1 of the module doc.
fn adjust<T: Float>(phases: &[T; 4]) -> Result<[T; 4], Error> {
    let mut t = phases.map(|p| p * T::HALF);
    // Each half phase is bounded too: the shift steps of the later stage count from it.
    let bound = T::from_u32(2 * MAX_ADJUST_STEPS + 1) * T::PI * T::HALF;
    if !t.iter().all(|x| x.abs() <= bound) {
        return Err(invalid(
            "phases",
            "a phase is too large: the reduction needs more than 4096 steps of pi; \
             the limit is |phase| <= 8193 pi",
        ));
    }
    let s0 = sum4(&t);
    // The steps are counted first, so a huge sum returns at once and never starts the loop.
    let steps = adjust_steps(s0).to_f64();
    // A NaN step count is rejected too, as the comparison with NaN never holds.
    if steps.is_nan() || steps > f64::from(MAX_ADJUST_STEPS) {
        return Err(invalid(
            "phases",
            "the sum is too large: the reduction needs more than 4096 steps of pi; \
             the limit is |sum of phases| <= 8193 pi",
        ));
    }
    let mut s = s0;
    while s > T::FRAC_PI_2 {
        let k = extreme(&t, true);
        let v = get(&t, k) - T::PI;
        set(&mut t, k, v);
        s = sum4(&t);
    }
    while s < -T::FRAC_PI_2 {
        let k = extreme(&t, false);
        let v = get(&t, k) + T::PI;
        set(&mut t, k, v);
        s = sum4(&t);
    }
    if s.abs() > T::from_f64(1.0 / 1024.0) {
        return Err(invalid(
            "phases",
            "must be the phases of a matrix of determinant 1",
        ));
    }
    Ok(t)
}

/// Step 3 of the module doc for one axis.
fn shift<T: Float>(c: &mut [T; 3], axis: usize, moves: &mut Moves) {
    let mut x = get(c, axis);
    let mut k = 0;
    while x > T::FRAC_PI_4 {
        x = x - T::FRAC_PI_2;
        k += 1;
    }
    while x <= -T::FRAC_PI_4 {
        x = x + T::FRAC_PI_2;
        k -= 1;
    }
    set(c, axis, x);
    if k != 0 {
        moves.push(ChamberMove::Shift { axis, k });
    }
}

/// A swap of `i < j` when `|c_i| < |c_j|`.
fn order<T: Float>(c: &mut [T; 3], i: usize, j: usize, moves: &mut Moves) {
    if get(c, i).abs() < get(c, j).abs() {
        c.swap(i, j);
        moves.push(ChamberMove::Swap { i, j });
    }
}

/// The sign change of `i` and `j`.
fn flip<T: Float>(c: &mut [T; 3], i: usize, j: usize, moves: &mut Moves) {
    set(c, i, -get(c, i));
    set(c, j, -get(c, j));
    moves.push(ChamberMove::Flip { i, j });
}

/// Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You
/// need it when you already have the phases and want the coordinates.
///
/// The reduction of magic-basis phases to the Weyl chamber, with the list of steps.
///
/// # Usage
///
/// Reduce eigenvalue phases of `U_B^T U_B` for a determinant-one operator; use
/// [`weyl_coordinates`](crate::weyl_coordinates) when starting from a matrix instead.
/// Supply four finite phases in radians, in any order. Their half sum must be within
/// `2^-10` of a multiple of `pi`; these are eigenvalue phases, not Weyl coordinates.
/// The result includes the reduction steps and `pi/4 >= c0 >= c1 >= |c2|` coordinates.
/// Near the `c0 = pi/4` face, snapping may put `c0` up to `4096` machine epsilons above it;
/// this tolerance is wider for `f32` than `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"phases"` for a NaN or infinite phase, or for phases whose half
/// sum is not within `2^-10` of a multiple of `pi`.
///
/// Limit: the reduction takes one step of `pi` per unit of the half sum's excess, so it
/// is defined only while the number of steps is at most 4096. That holds when every phase
/// has `|phase| <= 8193 pi` (about `25 737`) and `|phases[0] + phases[1] + phases[2] +
/// phases[3]| <= 8193 pi`. Larger phases, including `1e9`, `1e17`, `1.28e287` and the
/// largest finite value, return
/// [`Error::InvalidInput`] `"phases"` at once, without any step. The limit is the same in
/// step count for `f32` and `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::weyl_chamber;
/// let q = core::f64::consts::FRAC_PI_4;
/// // The phases of CNOT: 2 t = (pi/2, pi/2, -pi/2, -pi/2) in some order.
/// let r = weyl_chamber([-2.0 * q, -2.0 * q, 2.0 * q, 2.0 * q]).unwrap();
/// assert!((r.c[0] - q).abs() < 1e-15 && r.c[1].abs() < 1e-15 && r.c[2].abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`symmetric_unitary_eigen`](crate::symmetric_unitary_eigen) gives the phases.
/// [`weyl_coordinates`](crate::weyl_coordinates) starts from a matrix and calls this function.
/// [`kak_decompose`](crate::kak_decompose) uses the list of steps. The method is described in
/// [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`weyl_coordinates`](crate::weyl_coordinates) — extract coordinates directly from a matrix.
/// - [`symmetric_unitary_eigen`](crate::symmetric_unitary_eigen) — obtain the eigenvalue phases.
/// - [`canonical_gate`](crate::canonical_gate) — construct a gate from canonical coordinates.
///
/// # References
///
/// - Method: `docs/methods/chamber.md#weyl_chamber`.
/// - Zhang, J.; Vala, J.; Sastry, S.; Whaley, K. B. (2003), Geometric theory of nonlocal two-qubit operations; formula; not read.
/// - Tucci, R. R. (2005), An introduction to Cartan's KAK decomposition for QC programmers; algorithm; not read.
pub fn weyl_chamber<T: Float>(phases: [T; 4]) -> Result<ChamberReduction<T>, Error> {
    for p in phases {
        check_finite("phases", p)?;
    }
    let theta = adjust(&phases)?;
    let [t0, t1, _, t3] = theta;
    let raw = [
        (t0 + t1) * T::HALF,
        (t1 + t3) * T::HALF,
        (t0 + t3) * T::HALF,
    ];
    let mut c = raw;
    let mut moves = Moves {
        list: [ChamberMove::None; MAX_MOVES],
        count: 0,
    };
    for axis in 0..3 {
        shift(&mut c, axis, &mut moves);
    }
    order(&mut c, 0, 1, &mut moves);
    order(&mut c, 1, 2, &mut moves);
    order(&mut c, 0, 1, &mut moves);
    if get(&c, 0) < T::ZERO {
        flip(&mut c, 0, 2, &mut moves);
    }
    if get(&c, 1) < T::ZERO {
        flip(&mut c, 1, 2, &mut moves);
    }
    let snap = T::from_u32(4096) * T::EPSILON;
    if get(&c, 0) >= T::FRAC_PI_4 - snap && get(&c, 2) < T::ZERO {
        let v = get(&c, 0) - T::FRAC_PI_2;
        set(&mut c, 0, v);
        moves.push(ChamberMove::Shift { axis: 0, k: 1 });
        flip(&mut c, 0, 2, &mut moves);
    }
    Ok(ChamberReduction {
        theta,
        raw,
        c,
        moves: moves.list,
        count: moves.count,
    })
}

#[cfg(test)]
mod tests {
    use super::weyl_chamber;
    use crate::error::Error;
    use crate::float::Float;
    use crate::types::ChamberMove;

    #[test]
    fn extrema_choose_first_tie() {
        for (values, largest, expected) in [
            ([1.0_f64, 3.0, 3.0, 2.0], true, 1),
            ([3.0, 1.0, 1.0, 2.0], false, 1),
            ([0.0, 1.0, 2.0, 3.0], true, 3),
            ([3.0, 2.0, 1.0, 0.0], false, 3),
        ] {
            assert_eq!(super::extreme(&values, largest), expected);
        }
    }

    #[test]
    fn identity_and_swap_classes() {
        let r = weyl_chamber([0.0_f64; 4]).unwrap();
        assert_eq!(r.count, 0);
        assert!(r.c.iter().all(|x| Float::abs(*x) <= 0.0));
        // SWAP: 2 t = (pi/2, pi/2, pi/2, -3 pi/2).
        let h = core::f64::consts::FRAC_PI_2;
        let r = weyl_chamber([h, h, h, -3.0 * h]).unwrap();
        let q = core::f64::consts::FRAC_PI_4;
        assert!(r.c.iter().all(|x| Float::abs(*x - q) < 1e-15));
    }

    #[test]
    fn snap_and_errors() {
        // Raw (pi/4, 0.1, -0.2) -> ordered (pi/4, -0.2, 0.1) -> flips -> c2 < 0 on the face.
        let q = core::f64::consts::FRAC_PI_4;
        let (a, b, c) = (q, 0.1_f64, -0.2_f64);
        let t = [a - b + c, a + b - c, -a - b - c, -a + b + c];
        let r = weyl_chamber(t.map(|x| 2.0 * x)).unwrap();
        assert!(Float::abs(r.c[0] - q) < 1e-15);
        assert!(Float::abs(r.c[1] - 0.2) < 1e-15 && Float::abs(r.c[2] - 0.1) < 1e-15);
        assert!(r.moves[..r.count].iter().all(|m| *m != ChamberMove::None));
        assert!(matches!(
            weyl_chamber([0.5_f64, 0.0, 0.0, 0.0]),
            Err(Error::InvalidInput { name: "phases", .. })
        ));
        assert!(weyl_chamber([f32::NAN, 0.0, 0.0, 0.0]).is_err());
    }
}
