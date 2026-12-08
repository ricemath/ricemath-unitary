import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/unitary.js';
try {
  const js = readFileSync(new URL('../js/unitary.js', import.meta.url), 'utf8');
  const types = readFileSync(new URL('../js/unitary.d.ts', import.meta.url), 'utf8');
  const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
  const names = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(x => x[1]);
  assert(!/^export\s+(?:\{|default\b)/m.test(js), 'unsupported export syntax');
  const same = (a, b, label) => assert.deepEqual([...a].sort(), [...b].sort(), label);
  same(names, Object.keys(wrapper), 'JavaScript export names');
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  same(names, declarations.filter(x => !['interface', 'type'].includes(x[1])).map(x => x[2]), 'value declarations');
  const m = await wrapper.load(readFileSync(process.argv[2]));
  const members = name => {
    const body = types.match(new RegExp(`^export interface ${name} \\{\\n([\\s\\S]*?)^\\}`, 'm'));
    assert(body, `missing interface ${name}`);
    return [...body[1].matchAll(/^\s{2}([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(x => x[1]);
  };
  const functions = members('Functions'), unitary = members('Unitary');
  same(functions, Object.keys(m.f64), 'Functions f64 members');
  same(functions, Object.keys(m.f32), 'Functions f32 members');
  same(unitary, Object.keys(m), 'Unitary members');
  assert(!Object.hasOwn(pkg, 'private'), 'package is publishable (no "private" key)');
  assert(pkg.files.includes('ricemath_unitary_wasm.wasm'), 'package files list the .wasm'); assert.equal(pkg.name, '@ricemath/unitary', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies');
  console.log(`types check: ${names.length} exports, ${declarations.length} declarations, ${functions.length * 2 + unitary.length} members match`);
} catch (error) {
  console.error(`types check: ${error.message}`); process.exitCode = 1;
}
