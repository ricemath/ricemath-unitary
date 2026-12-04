import { KIND, UnitaryError } from "../../wasm/js/unitary.js";
import type { Complex, EulerAngles, Matrix } from "../../wasm/js/unitary.js";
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

function dimension(d: number): number {
  if (!Number.isInteger(d) || d < 1 || d > 16)
    throw new UnitaryError(KIND.INVALID_INPUT, "invalid_input", "d", "expected integer in 1..16");
  return d;
}
function slice(u: number[][]): Complex[] {
  const a = u.flat();
  if (a.length % 2) throw new UnitaryError(KIND.BAD_CALL, "bad_call", "u", "expected re, im pairs");
  return Array.from({ length: a.length / 2 }, (_, i): Complex => ({
    re: a[2 * i] ?? NaN,
    im: a[2 * i + 1] ?? NaN,
  }));
}
/** Measures the largest component of U dagger U - I.
 * @customfunction UNITARITY_DEFECT
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; unitarity not required.
 * @returns Dimensionless scalar.
 */
export function unitarity_defect(d: number, u: number[][]): number {
  return call(() => {
    return engine().f64.unitarityDefect(dimension(d), slice(u));
  });
}
/** Computes Tr(U dagger V), without dimension normalization.
 * @customfunction TRACE_OVERLAP
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns One row: real, imaginary, dimensionless.
 */
export function trace_overlap(d: number, u: number[][], v: number[][]): number[][] {
  return call(() => {
    const z = engine().f64.traceOverlap(dimension(d), slice(u), slice(v));
    return [[z.re, z.im]];
  });
}
/** Computes the Frobenius distance.
 * @customfunction FROBENIUS_DISTANCE
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar.
 */
export function frobenius_distance(d: number, u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.frobeniusDistance(dimension(d), slice(u), slice(v));
  });
}
/** Computes the distance up to global phase.
 * @customfunction PHASE_INVARIANT_DISTANCE
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar.
 */
export function phase_invariant_distance(d: number, u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.phaseInvariantDistance(dimension(d), slice(u), slice(v));
  });
}
/** Computes process fidelity.
 * @customfunction PROCESS_FIDELITY
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar.
 */
export function process_fidelity(d: number, u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.processFidelity(dimension(d), slice(u), slice(v));
  });
}
/** Computes average gate fidelity.
 * @customfunction AVERAGE_GATE_FIDELITY
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar.
 */
export function average_gate_fidelity(d: number, u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.averageGateFidelity(dimension(d), slice(u), slice(v));
  });
}
/** Computes stable average gate infidelity.
 * @customfunction AVERAGE_GATE_INFIDELITY
 * @param d Integer matrix dimension in [1, 16], dimensionless.
 * @param u d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @param v d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar.
 */
export function average_gate_infidelity(d: number, u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.averageGateInfidelity(dimension(d), slice(u), slice(v));
  });
}
/** Computes channel diamond distance from relative eigenphases.
 * @customfunction DIAMOND_DISTANCE_FROM_PHASES
 * @param phases 1 to 16 finite eigenphases in radians, row by row.
 * @returns Dimensionless scalar in [0, 2].
 */
export function diamond_distance_from_phases(phases: number[][]): number {
  return call(() => {
    return engine().f64.diamondDistanceFromPhases(phases.flat());
  });
}
/** Computes one-qubit channel diamond distance.
 * @customfunction DIAMOND_DISTANCE_ONE_QUBIT
 * @param u Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @param v Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless scalar in [0, 2].
 */
export function diamond_distance_one_qubit(u: number[][], v: number[][]): number {
  return call(() => {
    return engine().f64.diamondDistanceOneQubit(matrix(u), matrix(v));
  });
}
/** Computes canonical overlap.
 * @customfunction CANONICAL_OVERLAP
 * @param c Three finite angles in radians, row by row; no chamber restriction.
 * @param e Three finite angles in radians, row by row; no chamber restriction.
 * @returns One row: real, imaginary, dimensionless.
 */
export function canonical_overlap(c: number[][], e: number[][]): number[][] {
  return call(() => {
    const z = engine().f64.canonicalOverlap(c.flat(), e.flat());
    return [[z.re, z.im]];
  });
}
/** Computes canonical process fidelity.
 * @customfunction CANONICAL_PROCESS_FIDELITY
 * @param c Three finite angles in radians, row by row; no chamber restriction.
 * @param e Three finite angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless scalar in [0, 1].
 */
export function canonical_process_fidelity(c: number[][], e: number[][]): number {
  return call(() => {
    return engine().f64.canonicalProcessFidelity(c.flat(), e.flat());
  });
}
/** Computes canonical average gate infidelity.
 * @customfunction CANONICAL_AVERAGE_GATE_INFIDELITY
 * @param c Three finite angles in radians, row by row; no chamber restriction.
 * @param e Three finite angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless scalar in [0, 1].
 */
export function canonical_average_gate_infidelity(c: number[][], e: number[][]): number {
  return call(() => {
    return engine().f64.canonicalAverageGateInfidelity(c.flat(), e.flat());
  });
}
/** Removes global phase from the unitary polar factor.
 * @customfunction SPECIAL_UNITARY
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: x (dimensionless row-major re, im pairs), g in [-pi/4, pi/4] radians.
 */
export function special_unitary(u: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.specialUnitary(matrix(u));
    return [[...range(r.x).flat(), r.g]];
  });
}
/** Changes to the magic basis.
 * @customfunction MAGIC_BASIS
 * @param u Finite 4 by 8 re, im pairs; unitarity not required.
 * @returns Dimensionless matrix as rows of re, im pairs.
 */
export function magic_basis(u: number[][]): number[][] {
  return call(() => {
    return range(engine().f64.magicBasis(matrix(u)));
  });
}
/** Changes from the magic basis.
 * @customfunction FROM_MAGIC_BASIS
 * @param y Finite 4 by 8 re, im pairs; unitarity not required.
 * @returns Dimensionless matrix as rows of re, im pairs.
 */
export function from_magic_basis(y: number[][]): number[][] {
  return call(() => {
    return range(engine().f64.fromMagicBasis(matrix(y)));
  });
}
/** Decomposes a symmetric unitary matrix.
 * @customfunction SYMMETRIC_UNITARY_EIGEN
 * @param m Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. Componentwise asymmetry at most 2^-10.
 * @returns One row: phases (4 radians in [-pi, pi]), o (16 dimensionless row-major entries).
 */
export function symmetric_unitary_eigen(m: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.symmetricUnitaryEigen(matrix(m));
    return [[...r.phases, ...r.o.flat()]];
  });
}
/** Extracts the KAK factors of the unitary polar factor.
 * @customfunction KAK_DECOMPOSE
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns One row: phase, a0, a1, c, b0, b1; phase and c radians, matrices row-major re, im pairs, dimensionless.
 */
export function kak_decompose(u: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.kakDecompose(matrix(u));
    return [
      [
        r.phase,
        ...range(r.a0).flat(),
        ...range(r.a1).flat(),
        ...r.c,
        ...range(r.b0).flat(),
        ...range(r.b1).flat(),
      ],
    ];
  });
}
/** Synthesizes the unitary polar factor using three CNOTs.
 * @customfunction SYNTHESIZE
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Dimensionless matrix as rows of re, im pairs. Includes the fixed phase exp(-i pi/4).
 */
export function synthesize(u: number[][]): number[][] {
  return call(() => {
    return range(engine().f64.synthesize(matrix(u)));
  });
}
/** Computes Weyl chamber coordinates.
 * @customfunction WEYL_COORDINATES
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Column of three radians: pi/4 >= c0 >= c1 >= |c2|.
 */
export function weyl_coordinates(u: number[][]): number[][] {
  return call(() => {
    return column(engine().f64.weylCoordinates(matrix(u)));
  });
}
/** Computes Weyl coordinates after a qubit swap.
 * @customfunction MIRROR_WEYL_COORDINATES
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @returns Column of three radians: pi/4 >= c0 >= c1 >= |c2|.
 */
export function mirror_weyl_coordinates(u: number[][]): number[][] {
  return call(() => {
    return column(engine().f64.mirrorWeylCoordinates(matrix(u)));
  });
}
/** Maps canonical coordinates to three-CNOT circuit angles.
 * @customfunction THREE_CNOT_ANGLES
 * @param c Three finite angles in radians, row by row; no chamber restriction.
 * @returns Column of three circuit angles in radians.
 */
export function three_cnot_angles(c: number[][]): number[][] {
  return call(() => {
    return column(engine().f64.threeCnotAngles(c.flat()));
  });
}
/** Evaluates the three-CNOT circuit.
 * @customfunction THREE_CNOT_CIRCUIT
 * @param angles Three finite angles in radians, row by row; no chamber restriction.
 * @returns Dimensionless matrix as rows of re, im pairs.
 */
export function three_cnot_circuit(angles: number[][]): number[][] {
  return call(() => {
    return range(engine().f64.threeCnotCircuit(angles.flat()));
  });
}
/** Computes the mirrored canonical class.
 * @customfunction MIRROR_FROM_WEYL
 * @param c Three finite radians, row by row; pi/4 >= c0 >= c1 >= |c2| within 4096 eps.
 * @returns Column of three Weyl coordinates in radians.
 */
export function mirror_from_weyl(c: number[][]): number[][] {
  return call(() => {
    return column(engine().f64.mirrorFromWeyl(c.flat()));
  });
}
/** Counts the minimal CNOT gates for a canonical class.
 * @customfunction CNOT_COUNT_FROM_WEYL
 * @param c Three finite radians, row by row; pi/4 >= c0 >= c1 >= |c2| within 4096 eps.
 * @param tol Finite nonnegative absolute coordinate tolerance in radians.
 * @returns Dimensionless integer in [0, 3].
 */
export function cnot_count_from_weyl(c: number[][], tol: number): number {
  return call(() => {
    return engine().f64.cnotCountFromWeyl(c.flat(), tol);
  });
}
/** Counts the minimal CNOT gates for an operator.
 * @customfunction CNOT_COUNT
 * @param u Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.
 * @param tol Finite nonnegative absolute coordinate tolerance in radians.
 * @returns Dimensionless integer in [0, 3].
 */
export function cnot_count(u: number[][], tol: number): number {
  return call(() => {
    return engine().f64.cnotCount(matrix(u), tol);
  });
}
/** Tests whether a canonical class can maximally entangle a product state.
 * @customfunction IS_PERFECT_ENTANGLER
 * @param c Three finite radians, row by row; pi/4 >= c0 >= c1 >= |c2| within 4096 eps.
 * @returns TRUE or FALSE, dimensionless.
 */
export function is_perfect_entangler(c: number[][]): boolean {
  return call(() => {
    return engine().f64.isPerfectEntangler(c.flat());
  });
}
