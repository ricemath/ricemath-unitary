/** Status kinds; an encoded status may also contain an argument position.
 * @type {Readonly<{ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 }>}
 */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** An encoded module error, or a wrapper shape/name error (BAD_CALL). */
export class UnitaryError extends Error {
  /** @param {number} code @param {string} kindName @param {string} [field] @param {string} [reason] */
  constructor(code, kindName, field = '', reason = '') {
    const detail = [field, reason].filter(Boolean).join(': ');
    super(`${kindName} (code ${code})${detail ? `: ${detail}` : ''}`);
    this.name = 'UnitaryError';
    this.code = code;
    this.kind = code & 255;
    this.position = (code >> 8) - 1;
    this.kindName = kindName;
    this.field = field;
    this.reason = reason;
  }
}

/** @param {string} reason @returns {never} */
function badCall(reason) { throw new UnitaryError(KIND.BAD_CALL, 'bad_call', '', reason); }

// Argument kinds: n scalar, m2/m4 complex matrix, v3/v4 real vector, s complex slice.
/** @type {Array<[string, string, string[], string]>} */
const methods = [
  ['rx', 'rx', ['n'], 'm2'],
  ['ry', 'ry', ['n'], 'm2'],
  ['rz', 'rz', ['n'], 'm2'],
  ['u3', 'u3', ['n', 'n', 'n'], 'm2'],
  ['canonicalGate', 'canonical_gate', ['n', 'n', 'n'], 'm4'],
  ['kron', 'kron', ['m2', 'm2'], 'm4'],
  ['zyzAngles', 'zyz_angles', ['m2'], 'euler'],
  ['u3Angles', 'u3_angles', ['m2'], 'euler'],
  ['zxzAngles', 'zxz_angles', ['m2'], 'euler'],
  ['xyxAngles', 'xyx_angles', ['m2'], 'euler'],
  ['xzxAngles', 'xzx_angles', ['m2'], 'euler'],
  ['magicBasis', 'magic_basis', ['m4'], 'm4'],
  ['fromMagicBasis', 'from_magic_basis', ['m4'], 'm4'],
  ['symmetricUnitaryEigen', 'symmetric_unitary_eigen', ['m4'], 'eigen'],
  ['weylChamber', 'weyl_chamber', ['v4'], 'chamber'],
  ['weylCoordinates', 'weyl_coordinates', ['m4'], 'vector'],
  ['makhlinInvariants', 'makhlin_invariants', ['m4'], 'vector'],
  ['makhlinFromWeyl', 'makhlin_from_weyl', ['v3'], 'vector'],
  ['kakDecompose', 'kak_decompose', ['m4'], 'kak'],
  ['kronFactor', 'kron_factor', ['m4'], 'local'],
  ['specialUnitary', 'special_unitary', ['m4'], 'special'],
  ['unitarityDefect', 'unitarity_defect', ['n', 's'], 'scalar'],
  ['traceOverlap', 'trace_overlap', ['n', 's', 's'], 'complex'],
  ['processFidelity', 'process_fidelity', ['n', 's', 's'], 'scalar'],
  ['averageGateFidelity', 'average_gate_fidelity', ['n', 's', 's'], 'scalar'],
  ['averageGateInfidelity', 'average_gate_infidelity', ['n', 's', 's'], 'scalar'],
  ['frobeniusDistance', 'frobenius_distance', ['n', 's', 's'], 'scalar'],
  ['phaseInvariantDistance', 'phase_invariant_distance', ['n', 's', 's'], 'scalar'],
  ['yzyAngles', 'yzy_angles', ['m2'], 'euler'],
  ['zsxAngles', 'zsx_angles', ['m2'], 'angles'],
  ['psxAngles', 'psx_angles', ['m2'], 'angles'],
  ['rxx', 'rxx', ['n'], 'm4'],
  ['ryy', 'ryy', ['n'], 'm4'],
  ['rzz', 'rzz', ['n'], 'm4'],
  ['cphase', 'cphase', ['n'], 'm4'],
  ['fsim', 'fsim', ['n', 'n'], 'm4'],
  ['controlled', 'controlled', ['m2'], 'm4'],
  ['entanglingPowerFromWeyl', 'entangling_power_from_weyl', ['v3'], 'scalar'],
  ['entanglingPower', 'entangling_power', ['m4'], 'scalar'],
  ['locallyEquivalent', 'locally_equivalent', ['m4', 'm4', 'n'], 'boolean'],
  ['operatorSchmidtFromWeyl', 'operator_schmidt_from_weyl', ['v3'], 'angles'],
  ['operatorEntanglementFromWeyl', 'operator_entanglement_from_weyl', ['v3'], 'scalar'],
  ['operatorEntanglement', 'operator_entanglement', ['m4'], 'scalar'],
  ['diamondDistanceFromPhases', 'diamond_distance_from_phases', ['list'], 'scalar'],
  ['diamondDistanceOneQubit', 'diamond_distance_one_qubit', ['m2', 'm2'], 'scalar'],
  ['canonicalOverlap', 'canonical_overlap', ['v3', 'v3'], 'complex'],
  ['canonicalProcessFidelity', 'canonical_process_fidelity', ['v3', 'v3'], 'scalar'],
  ['canonicalAverageGateInfidelity', 'canonical_average_gate_infidelity', ['v3', 'v3'], 'scalar'],
  ['threeCnotAngles', 'three_cnot_angles', ['v3'], 'vector'],
  ['threeCnotCircuit', 'three_cnot_circuit', ['v3'], 'm4'],
  ['synthesize', 'synthesize', ['m4'], 'm4'],
  ['mirrorWeylCoordinates', 'mirror_weyl_coordinates', ['m4'], 'vector'],
  ['mirrorFromWeyl', 'mirror_from_weyl', ['v3'], 'vector'],
  ['cnotCountFromWeyl', 'cnot_count_from_weyl', ['v3', 'n'], 'scalar'],
  ['cnotCount', 'cnot_count', ['m4', 'n'], 'scalar'],
  ['isPerfectEntangler', 'is_perfect_entangler', ['v3'], 'boolean'],
];

/** @param {unknown} value @returns {number} */
function number(value) { return typeof value === 'number' ? value : badCall('expected number'); }
/** @param {unknown} value @returns {number[]} */
function complex(value) {
  if (typeof value !== 'object' || value === null || !('re' in value) || !('im' in value)) return badCall('expected complex');
  return [number(value.re), number(value.im)];
}
/** @param {string} kind @param {unknown} value @returns {number[]} */
function encode(kind, value) {
  if (kind === 'n') return [number(value)];
  if (!Array.isArray(value)) return badCall('expected array');
  if (kind === 'list') return Array.from(value, number);
  if (kind === 's') return Array.from(value, complex).flat();
  const d = Number(kind.slice(1));
  if (value.length !== d) return badCall(`expected ${kind}`);
  if (kind.startsWith('v')) return Array.from(value, number);
  return Array.from(value, row => {
    if (!Array.isArray(row) || row.length !== d) return badCall(`expected ${d} x ${d} matrix`);
    return Array.from(row, complex).flat();
  }).flat();
}
/** @param {string} kind @param {Float64Array} values */
function decode(kind, values) {
  let i = 0;
  const scalar = () => values[i++];
  const vector = (/** @type {number} */ n) => Array.from({ length: n }, scalar);
  const z = () => ({ re: scalar(), im: scalar() });
  const matrix = (/** @type {number} */ n, real = false) => Array.from({ length: n }, () => Array.from({ length: n }, /** @type {() => number | import('./unitary.d.ts').Complex} */ (real ? scalar : z)));
  switch (kind) {
    case 'm2': return matrix(2);
    case 'm4': return matrix(4);
    case 'scalar': return scalar();
    case 'boolean': return scalar() !== 0;
    case 'angles': return vector(4);
    case 'complex': return z();
    case 'vector': return vector(3);
    case 'euler': return { theta: scalar(), phi: scalar(), lambda: scalar(), phase: scalar() };
    case 'eigen': return { phases: vector(4), o: matrix(4, true) };
    case 'special': return { x: matrix(4), g: scalar() };
    case 'local': return { phase: scalar(), a: matrix(2), b: matrix(2) };
    case 'kak': return { phase: scalar(), a0: matrix(2), a1: matrix(2), c: vector(3), b0: matrix(2), b1: matrix(2) };
    case 'chamber': {
      const theta = vector(4), raw = vector(3), c = vector(3);
      const moves = Array.from({ length: 10 }, () => ({ kind: scalar(), a: scalar(), b: scalar() }));
      const count = scalar();
      return { theta, raw, c, moves: moves.slice(0, count), count };
    }
    default: return badCall('unknown result shape');
  }
}

/** File name of the module that the npm package ships next to this file. */
export const WASM_FILE = 'ricemath_unitary_wasm.wasm';

/** Read the packaged module: node:fs for a file: URL (Node), fetch otherwise (browser).
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Module names in variables: the wrapper is type-checked without Node type declarations.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const [{ readFile }, { fileURLToPath }] = /** @type {[{ readFile: (path: string) => Promise<Uint8Array> }, { fileURLToPath: (url: URL) => string }]} */ (await Promise.all([import(fsName), import(urlName)]));
    // A typed copy: its buffer is an ArrayBuffer, so old and new compilers accept it as BufferSource.
    return new Uint8Array(await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes or a compiled module with no imports. With no argument, load the packaged module.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<import('./unitary.d.ts').Unitary>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instantiated = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (await WebAssembly.instantiate(source, {}));
  const instance = instantiated instanceof WebAssembly.Instance ? instantiated : instantiated.instance;
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const abi = (name, ...args) => /** @type {(...args: number[]) => number} */ (exports[`rm_unitary_wasm_${name}`])(...args);
  /** @param {number} address @param {number} [length] @returns {string} */
  const text = (address, length) => {
    const bytes = new Uint8Array(memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const functionNames = Object.freeze(Array.from({ length: abi('function_count') }, (_, i) => text(abi('function_name', i))));
  /** @param {boolean} f32 @returns {import('./unitary.d.ts').Functions} */
  const functions = f32 => {
    /** @param {string} name @param {number[]} args @returns {Float64Array} */
    const call = (name, args) => {
      const additional = ['yzy_angles', 'zsx_angles', 'psx_angles', 'rxx', 'ryy', 'rzz', 'cphase', 'fsim', 'controlled', 'entangling_power_from_weyl', 'entangling_power', 'locally_equivalent', 'operator_schmidt_from_weyl', 'operator_entanglement_from_weyl', 'operator_entanglement', 'diamond_distance_from_phases', 'diamond_distance_one_qubit', 'canonical_overlap', 'canonical_process_fidelity', 'canonical_average_gate_infidelity', 'three_cnot_angles', 'three_cnot_circuit', 'synthesize', 'mirror_weyl_coordinates', 'mirror_from_weyl', 'cnot_count_from_weyl', 'cnot_count', 'is_perfect_entangler'];
      const id = additional.includes(name) ? 258 + additional.indexOf(name) : functionNames.indexOf(name);
      const extra = name === 'xyx_angles' || name === 'xzx_angles';
      if (id < 0 && !extra) return badCall('unknown function name');
      if (!Array.isArray(args)) return badCall('expected flat numeric arguments');
      Array.from(args, number);
      const address = abi('args', args.length);
      new Float64Array(memory.buffer, address, args.length).set(args);
      const code = extra ? abi(`${name}${f32 ? '_f32' : ''}`) : abi(f32 ? 'call_f32' : 'call', id);
      if (code !== KIND.OK) {
        const detail = abi('detail_ptr');
        const kindName = text(abi('kind_name', code));
        throw new UnitaryError(code, kindName, text(detail + 48, 32), text(detail + 80, 128));
      }
      const length = abi('result_len');
      const pointer = abi('result_ptr');
      return new Float64Array(new Float64Array(memory.buffer, pointer, length));
    };
    /** @type {Record<string, unknown>} */
    const result = { call };
    for (const [member, name, kinds, output] of methods) {
      result[member] = (/** @type {unknown[]} */ ...args) => {
        if (args.length !== kinds.length) return badCall('argument count');
        const encoded = kinds.map((kind, i) => encode(kind, args[i]));
        // Slice ABI includes u_len between d and the complex entries.
        if (kinds[1] === 's') encoded.splice(1, 0, [encoded[1].length / 2]);
        return decode(output, call(name, encoded.flat()));
      };
    }
    return /** @type {import('./unitary.d.ts').Functions} */ (/** @type {unknown} */ (result));
  };
  return { version: text(abi('version')), exports, functionNames, f64: functions(false), f32: functions(true) };
}
