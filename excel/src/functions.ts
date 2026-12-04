import { KIND, UnitaryError } from "../../wasm/js/unitary.js";
import type { EulerAngles, Matrix } from "../../wasm/js/unitary.js";
import { call, engine } from "./engine.ts";

function matrix(u: number[][]): Matrix {
  const d = u.length;
  if ((d !== 2 && d !== 4) || u.some((row): boolean => row.length !== 2 * d)) {
    throw new UnitaryError(KIND.BAD_CALL, "bad_call", "u", "expected square re, im pairs");
  }
  return u.map((row): { re: number; im: number }[] =>
    Array.from({ length: d }, (_, i): { re: number; im: number } => ({
      re: row[2 * i] ?? NaN,
      im: row[2 * i + 1] ?? NaN,
    })),
  );
}

function angles(e: EulerAngles): number[][] {
  return [[e.theta, e.phi, e.lambda, e.phase]];
}
/**
 * Reduces four eigenvalue phases to the Weyl chamber.
 * @customfunction WEYL_CHAMBER
 * @param phases Four finite radians, row by row; half sum within 2^-10 of a multiple of pi.
 * @returns One row: theta (4), raw (3), c (3) in radians, moves (kind, a, b), count.
 */
export function weyl_chamber(phases: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.weylChamber(phases.flat());
    return [
      [
        ...r.theta,
        ...r.raw,
        ...r.c,
        ...r.moves.flatMap((m): number[] => [m.kind, m.a, m.b]),
        r.count,
      ],
    ];
  });
}
/**
 * Extracts a Z-X-Z rotation sequence and global phase.
 * @customfunction ZXZ_ANGLES
 * @param u Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10.
 * @returns One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians.
 */
export function zxz_angles(u: number[][]): number[][] {
  return call((): number[][] => angles(engine().f64.zxzAngles(matrix(u))));
}
/**
 * Extracts an X-Y-X rotation sequence and global phase.
 * @customfunction XYX_ANGLES
 * @param u Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10.
 * @returns One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians.
 */
export function xyx_angles(u: number[][]): number[][] {
  return call((): number[][] => angles(engine().f64.xyxAngles(matrix(u))));
}
/**
 * Extracts an X-Z-X rotation sequence and global phase.
 * @customfunction XZX_ANGLES
 * @param u Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10.
 * @returns One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians.
 */
export function xzx_angles(u: number[][]): number[][] {
  return call((): number[][] => angles(engine().f64.xzxAngles(matrix(u))));
}

function range(u: Matrix): number[][] {
  return u.map((row): number[] => row.flatMap((z): number[] => [z.re, z.im]));
}
function column(v: number[]): number[][] {
  return v.map((x): number[] => [x]);
}
/** Extracts YZY angles and global phase.
 * @customfunction YZY_ANGLES
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians.
 */
export function yzy_angles(u: number[][]): number[][] {
  return call(() => angles(engine().f64.yzyAngles(matrix(u))));
}
/** Extracts ZYZ angles and global phase.
 * @customfunction ZYZ_ANGLES
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians.
 */
export function zyz_angles(u: number[][]): number[][] {
  return call(() => angles(engine().f64.zyzAngles(matrix(u))));
}
/** Extracts U3 angles and global phase.
 * @customfunction U3_ANGLES
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians.
 */
export function u3_angles(u: number[][]): number[][] {
  return call(() => angles(engine().f64.u3Angles(matrix(u))));
}
/** Extracts the ZSX sequence and global phase.
 * @customfunction ZSX_ANGLES
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: a2, a1, a0, phase in (-pi, pi], radians.
 */
export function zsx_angles(u: number[][]): number[][] {
  return call(() => [engine().f64.zsxAngles(matrix(u))]);
}
/** Extracts the PSX sequence and global phase.
 * @customfunction PSX_ANGLES
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: a2, a1, a0, phase in (-pi, pi], radians.
 */
export function psx_angles(u: number[][]): number[][] {
  return call(() => [engine().f64.psxAngles(matrix(u))]);
}
/** Constructs the RX gate.
 * @customfunction RX
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function rx(theta: number): number[][] {
  return call(() => range(engine().f64.rx(theta)));
}
/** Constructs the RY gate.
 * @customfunction RY
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function ry(theta: number): number[][] {
  return call(() => range(engine().f64.ry(theta)));
}
/** Constructs the RZ gate.
 * @customfunction RZ
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function rz(theta: number): number[][] {
  return call(() => range(engine().f64.rz(theta)));
}
/** Constructs the RXX gate.
 * @customfunction RXX
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function rxx(theta: number): number[][] {
  return call(() => range(engine().f64.rxx(theta)));
}
/** Constructs the RYY gate.
 * @customfunction RYY
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function ryy(theta: number): number[][] {
  return call(() => range(engine().f64.ryy(theta)));
}
/** Constructs the RZZ gate.
 * @customfunction RZZ
 * @param theta Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function rzz(theta: number): number[][] {
  return call(() => range(engine().f64.rzz(theta)));
}
/** Constructs the CPHASE gate.
 * @customfunction CPHASE
 * @param phi Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function cphase(phi: number): number[][] {
  return call(() => range(engine().f64.cphase(phi)));
}
/** Constructs the u3 gate.
 * @customfunction U3
 * @param theta Finite angle in radians.
 * @param phi Finite angle in radians.
 * @param lambda Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function u3(theta: number, phi: number, lambda: number): number[][] {
  return call(() => range(engine().f64.u3(theta, phi, lambda)));
}
/** Constructs the canonical_gate gate.
 * @customfunction CANONICAL_GATE
 * @param a Finite angle in radians.
 * @param b Finite angle in radians.
 * @param c Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function canonical_gate(a: number, b: number, c: number): number[][] {
  return call(() => range(engine().f64.canonicalGate(a, b, c)));
}
/** Constructs the fsim gate.
 * @customfunction FSIM
 * @param theta Finite angle in radians.
 * @param phi Finite angle in radians.
 * @returns Dimensionless matrix, rows of re, im pairs.
 */
export function fsim(theta: number, phi: number): number[][] {
  return call(() => range(engine().f64.fsim(theta, phi)));
}
/** Forms the Kronecker product, a on the most significant qubit.
 * @customfunction KRON
 * @param a Finite 2 by 4 re, im pairs; need not be unitary.
 * @param b Finite 2 by 4 re, im pairs; need not be unitary.
 * @returns Dimensionless 4 by 8 re, im pairs.
 */
export function kron(a: number[][], b: number[][]): number[][] {
  return call(() => range(engine().f64.kron(matrix(a), matrix(b))));
}
/** Constructs diag(I, u), with qubit zero as control.
 * @customfunction CONTROLLED
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless 2 by 4 re, im pairs.
 */
export function controlled(u: number[][]): number[][] {
  return call(() => range(engine().f64.controlled(matrix(u))));
}
/** Computes the Makhlin invariants.
 * @customfunction MAKHLIN_INVARIANTS
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless column: re G1, im G1, G2.
 */
export function makhlin_invariants(u: number[][]): number[][] {
  return call(() => column(engine().f64.makhlinInvariants(matrix(u))));
}
/** Computes Makhlin invariants from canonical angles.
 * @customfunction MAKHLIN_FROM_WEYL
 * @param c Three finite canonical angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless column: re G1, im G1, G2.
 */
export function makhlin_from_weyl(c: number[][]): number[][] {
  return call(() => column(engine().f64.makhlinFromWeyl(c.flat())));
}
/** Computes entangling power from canonical angles.
 * @customfunction ENTANGLING_POWER_FROM_WEYL
 * @param c Three finite canonical angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless scalar, nominal range [0, 2/9].
 */
export function entangling_power_from_weyl(c: number[][]): number {
  return call(() => engine().f64.entanglingPowerFromWeyl(c.flat()));
}
/** Computes entangling power.
 * @customfunction ENTANGLING_POWER
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar, nominal range [0, 2/9].
 */
export function entangling_power(u: number[][]): number {
  return call(() => engine().f64.entanglingPower(matrix(u)));
}
/** Computes normalized operator Schmidt coefficients.
 * @customfunction OPERATOR_SCHMIDT_FROM_WEYL
 * @param c Three finite canonical angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless descending column; nonnegative, squared sum one.
 */
export function operator_schmidt_from_weyl(c: number[][]): number[][] {
  return call(() => column(engine().f64.operatorSchmidtFromWeyl(c.flat())));
}
/** Computes operator linear entropy from canonical angles.
 * @customfunction OPERATOR_ENTANGLEMENT_FROM_WEYL
 * @param c Three finite canonical angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless scalar in [0, 3/4].
 */
export function operator_entanglement_from_weyl(c: number[][]): number {
  return call(() => engine().f64.operatorEntanglementFromWeyl(c.flat()));
}
/** Computes operator linear entropy of the unitary polar factor.
 * @customfunction OPERATOR_ENTANGLEMENT
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar in [0, 3/4].
 */
export function operator_entanglement(u: number[][]): number {
  return call(() => engine().f64.operatorEntanglement(matrix(u)));
}
/** Compares Makhlin invariants up to the absolute tolerance.
 * @customfunction LOCALLY_EQUIVALENT
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @param v Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @param tol Finite nonnegative absolute tolerance on dimensionless invariants.
 * @returns TRUE or FALSE, dimensionless.
 */
export function locally_equivalent(u: number[][], v: number[][], tol: number): boolean {
  return call(() => engine().f64.locallyEquivalent(matrix(u), matrix(v), tol));
}
/** Factors a local two-qubit gate into one-qubit factors.
 * @customfunction KRON_FACTOR
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: phase (radians), a then b (dimensionless row-major re, im pairs).
 */
export function kron_factor(u: number[][]): number[][] {
  return call(() => {
    const f = engine().f64.kronFactor(matrix(u));
    return [[f.phase, ...range(f.a).flat(), ...range(f.b).flat()]];
  });
}
