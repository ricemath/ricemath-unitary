// The npm page of @ricemath/unitary is wasm/js/README.md. This test runs each example block
// against the built module, compares the output with the text block after it, and checks the section order and the links.
// Run: node --test wasm/tests/readme.mjs (after the build; the module is target/wasm/ricemath_unitary_wasm.wasm,
// or the file named by RICEMATH_UNITARY_WASM). Under 1 second.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const wasm = process.env.RICEMATH_UNITARY_WASM ?? join(root, 'target', 'wasm', 'ricemath_unitary_wasm.wasm');

const sections = [
  '# @ricemath/unitary, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

/** @param {string} text Returns each fenced js block with the fenced text block right after it ("Printed result:" between). */
const examples = (text) => {
  const lines = text.split('\n');
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.indexOf('```', i + 1);
    assert.ok(close > i, 'the js block is closed');
    if (lines[close + 1] !== '' || lines[close + 2] !== 'Printed result:' || lines[close + 4] !== '```text') continue;
    const end = lines.indexOf('```', close + 5);
    assert.ok(end > close, 'the text block is closed');
    out.push({ line: i + 1, code: lines.slice(i + 1, close).join('\n'), expected: lines.slice(close + 5, end) });
  }
  return out;
};

/** @param {string} text Returns the problems found: names of ricemath-unitary-rust and links not starting with https://. */
export const linkProblems = (text) => {
  const problems = [];
  text.split('\n').forEach((line, i) => {
    if (line.includes('ricemath-unitary-rust')) problems.push(`line ${i + 1} names ricemath-unitary-rust: ${line}`);
    const targets = [...line.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
    targets.push(...[...line.matchAll(/\bhttp:\/\/\S+/g)].map((m) => m[0]));
    for (const t of targets) if (!t.startsWith('https://') && !t.startsWith('#')) problems.push(`line ${i + 1} has a link that does not start with https://: ${t}`);
  });
  return problems;
};

test('every example of the page runs on the built module and prints the block that follows it', () => {
  assert.ok(existsSync(wasm), `built module present: ${wasm} (run the WebAssembly build step first)`);
  const list = examples(readFileSync(join(js, 'README.md'), 'utf8'));
  assert.ok(list.length >= 28, `the page has an example for each of the 26 functions and the quick start (found ${list.length})`);
  const dir = mkdtempSync(join(tmpdir(), 'unitary-readme-'));
  try {
    copyFileSync(join(js, 'unitary.js'), join(dir, 'unitary.js'));
    copyFileSync(wasm, join(dir, 'ricemath_unitary_wasm.wasm'));
    for (const ex of list) {
      writeFileSync(join(dir, 'example.mjs'), ex.code.replace("'@ricemath/unitary'", "'./unitary.js'") + '\n');
      const r = spawnSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
      assert.equal(r.status, 0, `example at line ${ex.line} failed:\n${r.stderr}`);
      assert.deepEqual(r.stdout.trimEnd().split('\n'), ex.expected, `example at line ${ex.line}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('each function of the library has its own section with the parts of the form', () => {
  const text = readFileSync(join(js, 'README.md'), 'utf8');
  const names = ['rx', 'ry', 'rz', 'u3', 'canonicalGate', 'kron', 'specialUnitary', 'magicBasis', 'fromMagicBasis',
    'symmetricUnitaryEigen', 'unitarityDefect', 'traceOverlap', 'processFidelity', 'averageGateFidelity',
    'averageGateInfidelity', 'frobeniusDistance', 'phaseInvariantDistance', 'zyzAngles', 'u3Angles', 'zxzAngles',
    'weylChamber', 'weylCoordinates', 'makhlinInvariants', 'makhlinFromWeyl', 'kakDecompose', 'kronFactor'];
  const parts = text.split('\n### ').slice(1);
  for (const n of names) {
    const part = parts.find((p) => p.startsWith(`\`${n}\`\n`));
    assert.ok(part, `section for ${n}`);
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Single precision', 'Example', 'Method']) {
      assert.ok(part.includes(`- **${label}:**`), `${n} has ${label}`);
    }
  }
});

test('the sections are in the order of the row', () => {
  const lines = readFileSync(join(js, 'README.md'), 'utf8').split('\n');
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names ricemath-unitary-rust', () => {
  assert.deepEqual(linkProblems(readFileSync(join(js, 'README.md'), 'utf8')), []);
  assert.ok(readFileSync(join(js, 'README.md'), 'utf8').includes('https://github.com/ricemath/ricemath-unitary/blob/main/docs/wasm.md'));
});

test('a line that names ricemath-unitary-rust fails and the problem names the line', () => {
  const problems = linkProblems('a\nsee https://github.com/ricemath/ricemath-unitary-rust/x\n[d](docs/wasm.md)');
  assert.equal(problems.length, 2);
  assert.match(problems[0], /^line 2 names ricemath-unitary-rust/);
  assert.match(problems[1], /^line 3 /);
});
