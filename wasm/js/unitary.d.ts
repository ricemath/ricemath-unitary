export declare const KIND: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export declare class UnitaryError extends Error {
  constructor(code: number, kindName: string, field?: string, reason?: string);
  name: string;
  code: number;
  kind: number;
  position: number;
  kindName: string;
  field: string;
  reason: string;
}
export interface Complex { re: number; im: number }
export type Matrix = Complex[][];
export interface EulerAngles { theta: number; phi: number; lambda: number; phase: number }
export interface SymmetricEigen { phases: number[]; o: number[][] }
export interface ChamberMove { kind: number; a: number; b: number }
export interface ChamberReduction { theta: number[]; raw: number[]; c: number[]; moves: ChamberMove[]; count: number }
export interface KakDecomposition { phase: number; a0: Matrix; a1: Matrix; c: number[]; b0: Matrix; b1: Matrix }
export interface LocalFactors { phase: number; a: Matrix; b: Matrix }
export interface Functions {
  diamondDistanceFromPhases(phases: number[]): number;
  diamondDistanceOneQubit(u: Matrix, v: Matrix): number;
  canonicalOverlap(c: number[], e: number[]): Complex;
  canonicalProcessFidelity(c: number[], e: number[]): number;
  canonicalAverageGateInfidelity(c: number[], e: number[]): number;
  threeCnotAngles(c: number[]): number[];
  threeCnotCircuit(angles: number[]): Matrix;
  synthesize(u: Matrix): Matrix;
  mirrorWeylCoordinates(u: Matrix): number[];
  mirrorFromWeyl(c: number[]): number[];
  cnotCountFromWeyl(c: number[], tol: number): number;
  cnotCount(u: Matrix, tol: number): number;
  isPerfectEntangler(c: number[]): boolean;
  call(name: string, args: number[]): Float64Array;
  yzyAngles(u: Matrix): EulerAngles;
  zsxAngles(u: Matrix): number[];
  psxAngles(u: Matrix): number[];
  rxx(theta: number): Matrix;
  ryy(theta: number): Matrix;
  rzz(theta: number): Matrix;
  cphase(phi: number): Matrix;
  fsim(theta: number, phi: number): Matrix;
  controlled(u: Matrix): Matrix;
  entanglingPowerFromWeyl(c: number[]): number;
  entanglingPower(u: Matrix): number;
  locallyEquivalent(u: Matrix, v: Matrix, tol: number): boolean;
  operatorSchmidtFromWeyl(c: number[]): number[];
  operatorEntanglementFromWeyl(c: number[]): number;
  operatorEntanglement(u: Matrix): number;
  rx(theta: number): Matrix;
  ry(theta: number): Matrix;
  rz(theta: number): Matrix;
  u3(theta: number, phi: number, lambda: number): Matrix;
  canonicalGate(a: number, b: number, c: number): Matrix;
  kron(a: Matrix, b: Matrix): Matrix;
  zyzAngles(u: Matrix): EulerAngles;
  u3Angles(u: Matrix): EulerAngles;
  zxzAngles(u: Matrix): EulerAngles;
  xyxAngles(u: Matrix): EulerAngles;
  xzxAngles(u: Matrix): EulerAngles;
  magicBasis(u: Matrix): Matrix;
  fromMagicBasis(y: Matrix): Matrix;
  symmetricUnitaryEigen(m: Matrix): SymmetricEigen;
  weylChamber(phases: number[]): ChamberReduction;
  weylCoordinates(u: Matrix): number[];
  makhlinInvariants(u: Matrix): number[];
  makhlinFromWeyl(c: number[]): number[];
  kakDecompose(u: Matrix): KakDecomposition;
  kronFactor(u: Matrix): LocalFactors;
  specialUnitary(u: Matrix): { x: Matrix; g: number };
  unitarityDefect(d: number, u: Complex[]): number;
  traceOverlap(d: number, u: Complex[], v: Complex[]): Complex;
  processFidelity(d: number, u: Complex[], v: Complex[]): number;
  averageGateFidelity(d: number, u: Complex[], v: Complex[]): number;
  averageGateInfidelity(d: number, u: Complex[], v: Complex[]): number;
  frobeniusDistance(d: number, u: Complex[], v: Complex[]): number;
  phaseInvariantDistance(d: number, u: Complex[], v: Complex[]): number;
}
export interface Unitary {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** File name of the module packaged next to unitary.js. */
export declare const WASM_FILE: 'ricemath_unitary_wasm.wasm';
/** Instantiate bytes or a compiled module; with no argument, load the packaged ricemath_unitary_wasm.wasm. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Unitary>;
