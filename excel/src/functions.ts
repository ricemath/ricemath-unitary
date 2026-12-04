import { KIND, UnitaryError } from "../../wasm/js/unitary.js";
import type { EulerAngles, Matrix } from "../../wasm/js/unitary.js";
import { call, engine } from "./engine.ts";

function matrix(u: number[][]): Matrix {
  if (u.length !== 2 || u.some((row): boolean => row.length !== 4)) {
    throw new UnitaryError(KIND.BAD_CALL, "bad_call", "u", "expected 2 rows of re, im pairs");
  }
  return u.map((row): { re: number; im: number }[] => [
    { re: row[0] ?? NaN, im: row[1] ?? NaN },
    { re: row[2] ?? NaN, im: row[3] ?? NaN },
  ]);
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
