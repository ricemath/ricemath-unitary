// The npm page of @ricemath/unitary is wasm/js/README.md. This test runs its first "Example (Node)" block
// against the built module, checks the output given in the comments, the section order and the links.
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
  '# @ricemath/unitary', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/** @param {string} text @param {string} wanted Heading line. Returns the first fenced js block after it. */
const firstBlock = (text, wanted) => {
  const lines = text.split('\n');
  const start = lines.indexOf(wanted);
  assert.ok(start >= 0, `README has the section ${wanted}`);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open > start, `section ${wanted} has a js block`);
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(close > open, 'the js block is closed');
  return lines.slice(open + 1, close);
};

/** @param {string} text Returns the problems found: names of ricemath-unitary-rust and links not starting with https://. */
export const linkProblems = (text) => {
  const problems = [];
  text.split('\n').forEach((line, i) => {
    if (line.includes('ricemath-unitary-rust')) problems.push(`line ${i + 1} names ricemath-unitary-rust: ${line}`);
    const targets = [...line.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
    targets.push(...[...line.matchAll(/\bhttp:\/\/\S+/g)].map((m) => m[0]));
    for (const t of targets) if (!t.startsWith('https://')) problems.push(`line ${i + 1} has a link that does not start with https://: ${t}`);
  });
  return problems;
};

test('the first Node example runs on the built module and prints the output of its comments', () => {
  assert.ok(existsSync(wasm), `built module present: ${wasm} (run the WebAssembly build step first)`);
  const block = firstBlock(readFileSync(join(js, 'README.md'), 'utf8'), '## Example (Node)');
  const expected = block.flatMap((l) => (l.includes('// prints: ') ? [l.slice(l.indexOf('// prints: ') + 11)] : []));
  assert.ok(expected.length >= 2, 'the example gives expected output in comments');
  const dir = mkdtempSync(join(tmpdir(), 'unitary-readme-'));
  try {
    copyFileSync(join(js, 'unitary.js'), join(dir, 'unitary.js'));
    copyFileSync(wasm, join(dir, 'ricemath_unitary_wasm.wasm'));
    writeFileSync(join(dir, 'example.mjs'), block.join('\n').replace("'@ricemath/unitary'", "'./unitary.js'") + '\n');
    const r = spawnSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
    assert.equal(r.status, 0, `example failed:\n${r.stderr}`);
    assert.deepEqual(r.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row', () => {
  const lines = readFileSync(join(js, 'README.md'), 'utf8').split('\n');
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names ricemath-unitary-rust', () => {
  assert.deepEqual(linkProblems(readFileSync(join(js, 'README.md'), 'utf8')), []);
  assert.ok(readFileSync(join(js, 'README.md'), 'utf8').includes('https://github.com/ricemath/ricemath-unitary/blob/HEAD/docs/wasm.md'));
});

test('a line that names ricemath-unitary-rust fails and the problem names the line', () => {
  const problems = linkProblems('a\nsee https://github.com/ricemath/ricemath-unitary-rust/x\n[d](docs/wasm.md)');
  assert.equal(problems.length, 2);
  assert.match(problems[0], /^line 2 names ricemath-unitary-rust/);
  assert.match(problems[1], /^line 3 /);
});
