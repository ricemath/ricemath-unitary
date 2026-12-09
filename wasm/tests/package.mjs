// The npm package @ricemath/unitary: build it with wasm/build-npm.sh, pack it, install the tarball offline
// into a temporary folder, and call load() with no argument and load(bytes) against a recorded fixture result.
// Run: node --test wasm/tests/package.mjs (under 1 minute when the cargo build is cached).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const env = { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}:${process.env.PATH ?? ''}` };
const files = ['unitary.js', 'unitary.d.ts', 'ricemath_unitary_wasm.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

/** @param {string} command @param {string[]} args @param {string} cwd */
const run = (command, args, cwd) => {
  const r = spawnSync(command, args, { cwd, env, encoding: 'utf8', maxBuffer: 1 << 26 });
  assert.equal(r.status, 0, `${command} ${args.join(' ')}\n${r.stdout}\n${r.stderr}`);
  return r.stdout;
};

// Child script: runs inside the install folder, so '@ricemath/unitary' resolves through node_modules.
const child = `
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { load, WASM_FILE } from '@ricemath/unitary';
const bits = v => [...new BigUint64Array(Float64Array.from(v).buffer)].map(x => x.toString(16).padStart(16, '0')).join(',');
const values = t => new Float64Array(BigUint64Array.from(t === '-' ? [] : t.split(','), x => BigInt('0x' + x)).buffer);
const rows = readFileSync(process.argv[2], 'utf8').split('\\n').map(l => l.split('\\t'));
const noArg = await load();
const row = rows.find(r => r[0] === 'R' && r[1] === 'f64' && r[5] === '0' && noArg.functionNames.includes(r[2]));
const wasmPath = createRequire(import.meta.url).resolve('@ricemath/unitary').replace(/unitary\\.js$/, WASM_FILE);
const withBytes = await load(readFileSync(wasmPath));
const args = [...values(row[4])];
console.log(JSON.stringify({ name: row[2], row: row[3], expected: row[6], noArg: bits(noArg.f64.call(row[2], args)), withBytes: bits(withBytes.f64.call(row[2], args)), wasmPath }));
`;

const cargoToml = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const rootRepository = (cargoToml.match(/^repository\s*=\s*"([^"]+)"/m) ?? [])[1];
const rootVersion = (cargoToml.match(/^version\s*=\s*"([^"]+)"/m) ?? [])[1];
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));

test('package.json metadata names the repository in the root Cargo.toml', () => {
  assert.ok(rootRepository, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${rootRepository}.git`, 'package.json field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field repository.directory must be "wasm/js"');
  assert.ok(String(pkg.homepage).startsWith(rootRepository), 'package.json field homepage must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url).startsWith(rootRepository), 'package.json field bugs.url must start with the Cargo.toml repository');
  assert.equal(pkg.version, rootVersion, 'package.json field version must equal the root Cargo.toml version');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field keywords must be a non-empty list');
});

test('npm pack tarball installs offline and load() with no argument matches the recorded results', () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  for (const f of files) assert.ok(existsSync(join(js, f)), `build-npm.sh output missing: wasm/js/${f}`);
  const tmp = mkdtempSync(join(tmpdir(), 'unitary-npm-'));
  try {
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], js));
    const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
    assert.ok(listed.includes('ricemath_unitary_wasm.wasm'), 'tarball lists the .wasm file');
    assert.deepEqual(listed, [...files, 'package.json'].sort(), 'tarball holds only the "files" list and package.json');
    const tarball = join(tmp, packed[0].filename);
    const app = join(tmp, 'app');
    run('mkdir', ['-p', app], tmp);
    writeFileSync(join(app, 'package.json'), '{"name":"unitary-package-check","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], app);
    const fixtures = join(tmp, 'fixture_results.tsv');
    writeFileSync(fixtures, run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-unitary-wasm', '--example', 'fixture_results'], root));
    writeFileSync(join(app, 'check.mjs'), child);
    const out = JSON.parse(run(process.execPath, [join(app, 'check.mjs'), fixtures], app));
    assert.ok(out.wasmPath.startsWith(join(app, 'node_modules')), `module loaded from the installed package: ${out.wasmPath}`);
    assert.equal(out.noArg, out.expected, `load() ${out.name} ${out.row}`);
    assert.equal(out.withBytes, out.expected, `load(bytes) ${out.name} ${out.row}`);
    for (const f of listed) {
      assert.ok(!readFileSync(join(js, f), 'utf8').includes('ricemath-unitary-rust'), `tarball file ${f} must not contain the text "ricemath-unitary-rust"`);
    }
    assert.ok(readFileSync(join(app, 'node_modules', '@ricemath', 'unitary', 'package.json'), 'utf8').includes('"version"'));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
