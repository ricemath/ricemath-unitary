import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { Worker } from 'node:worker_threads';
import { load, UnitaryError, KIND } from '../js/unitary.js';
try {
  const module = new WebAssembly.Module(readFileSync(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
  const m = await load(module), e = m.exports, failures = [], counts = { f64: 0, f32: 0 }, names = new Set();
  const bits = values => {
    const a = Float64Array.from(values);
    return [...new BigUint64Array(a.buffer)].map(x => x.toString(16).padStart(16, '0')).join(',');
  };
  const values = text => {
    const a = BigUint64Array.from(text === '-' ? [] : text.split(','), x => BigInt(`0x${x}`));
    return new Float64Array(a.buffer);
  };
  let end, total = 0, ended = false;
  for (const line of readFileSync(0, 'utf8').trimEnd().split('\n')) {
    if (line.startsWith('END ')) { assert(!ended, 'duplicate END'); end = Number(line.slice(4)); ended = true; continue; }
    assert(!ended, 'row after END');
    const [tag, type, name, row, args, code, expected, field, ...extra] = line.split('\t');
    assert(tag === 'R' && Object.hasOwn(counts, type) && extra.length === 0, `bad row: ${line}`);
    counts[type]++; total++; names.add(name);
    try {
      const id = m.functionNames.indexOf(name); assert(id >= 0, 'unknown function');
      const input = values(args), pointer = e.rm_unitary_wasm_args(input.length);
      new Float64Array(e.memory.buffer, pointer, input.length).set(input);
      const actual = (type === 'f64' ? e.rm_unitary_wasm_call : e.rm_unitary_wasm_call_f32)(id);
      assert.equal(actual, Number(code), 'code');
      if (actual === 0) {
        const result = new Float64Array(e.memory.buffer, e.rm_unitary_wasm_result_ptr(), e.rm_unitary_wasm_result_len());
        assert.equal(result.length, values(expected).length, 'result count');
        assert.equal(bits(result), expected, 'result bits');
      } else {
        const bytes = new Uint8Array(e.memory.buffer, e.rm_unitary_wasm_detail_ptr() + 48, 32);
        const actualField = new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
        assert.equal(actualField || '-', field, 'error field');
      }
    } catch (error) { failures.push(`${type} ${name} ${row}: ${error.message}`); }
  }
  assert.equal(total, end, 'END count'); assert.equal(total, 738, 'fixture count');
  assert.equal(counts.f64, 369, 'f64 count'); assert.equal(counts.f32, 369, 'f32 count');
  assert.equal(m.functionNames.length, 26, 'function count');
  for (const name of m.functionNames) assert(names.has(name), `no fixture row: ${name}`);
  if (failures.length) throw new Error(`${failures.length} replay differences:\n${failures.slice(0, 20).join('\n')}`);
  const extra = spawnSync(new URL('../../target/debug/examples/fixture_results', import.meta.url).pathname, ['--excel'], { encoding: 'utf8' });
  assert.equal(extra.status, 0, extra.stderr);
  const extraNames = new Set(); let extraCount = 0;
  for (const line of extra.stdout.trimEnd().split('\n')) {
    if (line.startsWith('END ')) { assert.equal(extraCount, Number(line.slice(4))); continue; }
    const [, type, name, row, args, code, expected, field] = line.split('\t');
    extraNames.add(name); extraCount++;
    try {
      if (Number(code) === 0) assert.equal(bits(m[type].call(name, [...values(args)])), expected, row);
      else assert.throws(() => m[type].call(name, [...values(args)]), error => error instanceof UnitaryError && error.code === Number(code) && (error.field || '-') === field, row);
    } catch (error) { failures.push(`${type} ${name} ${row}: ${error.message}`); }
  }
  assert.equal(extraCount, 1386, 'extended fixture count'); assert.equal(extraNames.size, 30, 'extended function coverage');
  if (failures.length) throw new Error(failures.join('\n'));
  const freshCounts = new Map();
  assert(process.env.RICEMATH_UNITARY_FRESH_RESULTS, 'fresh replay stream required');
  for (const line of readFileSync(process.env.RICEMATH_UNITARY_FRESH_RESULTS, 'utf8').split('\n')) {
    if (!line.startsWith('F\t')) continue;
    const [, type, name, dimension, args, oracle, bound, native] = line.split('\t');
    const input = args.split(';').map(Number), d = Number(dimension);
    if (d) input.unshift(d, d * d);
    const raw = [...m[type].call(name, input)];
    assert.equal(bits(raw), bits(native.split(';').map(Number)), `${type} ${name} fresh bits`);
    let observed = raw;
    if (name === 'symmetric_unitary_eigen') observed = raw.slice(0, 4);
    else if (name === 'weyl_chamber') observed = raw.slice(7, 10);
    else if (name === 'kak_decompose') observed = raw.slice(17, 20);
    else if (name === 'kron_factor') observed = [1, 3, 9, 11].map(j => Math.hypot(raw[j], raw[j + 1]));
    const expected = oracle.split(';').map(Number);
    assert.equal(observed.length, expected.length);
    observed.forEach((v, j) => assert(Math.abs(v - expected[j]) <= Number(bound), `${type} ${name} fresh oracle`));
    const key = `${type} ${name}`;
    freshCounts.set(key, (freshCounts.get(key) || 0) + 1);
  }
  assert.equal(freshCounts.size, 52);
  for (const count of freshCounts.values()) assert.equal(count, 10);
  assert.deepEqual(Object.values(KIND), [0, 1, 2, 3, 4, 5, 100]);
  for (let kind = 1; kind <= 5; kind++) {
    const error = new UnitaryError(512 + kind, 'probe', 'phi', 'mapping probe');
    assert.deepEqual([error.code, error.kind, error.position, error.field, error.reason], [512 + kind, kind, 1, 'phi', 'mapping probe']);
  }
  for (const type of ['f64', 'f32']) {
    assert.throws(() => m[type].rx(NaN), error => error instanceof UnitaryError && error.kind === 1 && error.position === 0 && error.field === 'theta' && error.reason === 'must be finite');
    assert.throws(() => m[type].kronFactor(m[type].canonicalGate(0.5, 0.25, 0.125)), error => error instanceof UnitaryError && error.kind === 2 && error.reason.length > 0);
  }
  // Separate worker instances own their wasm buffers and error details.
  await Promise.all(Array.from({ length: 4 }, (_, worker) => new Promise((resolve, reject) => {
    const task = new Worker(`
      const { parentPort, workerData } = require('node:worker_threads');
      (async () => {
        const { load } = await import(workerData.wrapper);
        const m = await load(workerData.module);
        for (let i = 0; i < 20; i++) {
          const angle = (workerData.worker + i + 1) / 128;
          const result = m.f64.rx(angle);
          if (Math.abs(result[0][0].re - Math.cos(angle / 2)) > 1e-14) throw Error('worker result');
          try { m.f64.rx(NaN); throw Error('missing failure'); }
          catch (error) { if (error.code !== 257 || error.field !== 'theta') throw error; }
        }
        parentPort.postMessage('ok');
      })().catch(error => { throw error; });
    `, { eval: true, workerData: { worker, module, wrapper: new URL('../js/unitary.js', import.meta.url).href } });
    task.on('error', reject);
    task.on('message', result => { try { assert.equal(result, 'ok'); } catch (error) { reject(error); } });
    task.on('exit', code => code === 0 ? resolve(undefined) : reject(new Error(`worker exit ${code}`)));
  })));
  console.log('fresh binding replay: 520 points, Rust bits and independent analytic bounds');
  let checks = 0;
  const flat = value => {
    if (typeof value === 'number') return [value];
    if (Array.isArray(value)) return value.flatMap(flat);
    return Object.values(value).flatMap(flat);
  };
  for (const type of ['f64', 'f32']) {
    const f = m[type], local = f.kron(f.rx(0.3), f.ry(0.4)), gate = f.canonicalGate(0.1, 0.05, 0.025);
    const cases = [
      ['rx', 'rx', [0.3]], ['u3', 'u3', [0.3, 0.4, 0.5]],
      ['canonicalGate', 'canonical_gate', [0.1, 0.05, 0.025]], ['zyzAngles', 'zyz_angles', [f.rx(0.3)]], ['weylChamber', 'weyl_chamber', [[0.1, 0.2, -0.1, -0.2]]],
      ['weylCoordinates', 'weyl_coordinates', [gate]], ['kakDecompose', 'kak_decompose', [gate]], ['kronFactor', 'kron_factor', [local]], ['specialUnitary', 'special_unitary', [gate]],
      ['traceOverlap', 'trace_overlap', [4, gate.flat(), gate.flat()]], ['processFidelity', 'process_fidelity', [4, gate.flat(), gate.flat()]],
    ];
    for (const [member, name, args] of cases) {
      const input = args.flatMap(flat);
      if (['traceOverlap', 'processFidelity'].includes(member)) input.splice(1, 0, args[1].length);
      let expected = [...f.call(name, input)];
      if (member === 'weylChamber') { const count = expected.at(-1); expected = [...expected.slice(0, 10 + 3 * count), count]; }
      assert.equal(bits(flat(f[member](...args))), bits(expected), `${type}.${member}`); checks++;
    }
  }
  assert.throws(() => m.f64.kronFactor(m.f64.canonicalGate(0.5, 0.25, 0.125)), error => error instanceof UnitaryError && error.kind === 2); checks++;
  assert.throws(() => m.f64.rx(NaN), error => error instanceof UnitaryError && error.code === 257 && error.field === 'theta'); checks++;
  const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
  console.log(`wasm replay: ${total} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${extraCount} extended rows, ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay: ${error.message}`); process.exitCode = 1;
}
