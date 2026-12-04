// Regression tests of the gate prerequisite block and the workflow pin check.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const gate = resolve("tools/gate.sh");
const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl",
  "perlcritic", "perltidy", "podchecker", "prove", "python3", "ruff", "rustup", "staticcheck",
  "tsc", "wine", "x86_64-w64-mingw32-gcc",
];
const TARGETS = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];
const BASIC = ["dirname", "grep", "cat", "sed", "env"];

function script(name, installed) {
  if (name === "cargo") {
    return '#!/bin/sh\ncase "$1" in fmt|clippy) [ "$2" = --version ] && exit 0;; esac\necho unexpected cargo invocation >&2\nexit 73\n';
  }
  if (name === "rustup") {
    return installed === null ? "#!/bin/sh\nexit 9\n" : `#!/bin/sh\nprintf '%s\\n' ${installed.map((t) => `'${t}'`).join(" ")}\n`;
  }
  return "#!/bin/sh\nexit 0\n";
}

function runGate({ missing = null, targets = TARGETS, env = {} } = {}) {
  const home = mkdtempSync(join(tmpdir(), "gate-home-"));
  const bin = join(home, "bin");
  mkdirSync(bin);
  for (const tool of TOOLS) {
    if (tool === missing) continue;
    const path = join(bin, tool);
    writeFileSync(path, script(tool, targets));
    chmodSync(path, 0o755);
  }
  for (const b of BASIC) {
    for (const dir of ["/usr/bin", "/bin"]) {
      try { symlinkSync(join(dir, b), join(bin, b)); break; } catch { /* next dir */ }
    }
  }
  return spawnSync("/bin/bash", [gate], {
    env: { HOME: home, PATH: bin, ...env },
    encoding: "utf8",
  });
}

function assertRefused(r, message) {
  const all = r.stdout + r.stderr;
  assert.equal(r.status, 1, all);
  assert.ok(all.includes(message), all);
  assert.ok(!all.includes("SKIPPED"), all);
  assert.ok(!all.includes("GATE GREEN"), all);
  assert.ok(!all.includes("unexpected cargo invocation"), all);
}

for (const tool of TOOLS) {
  test(`missing tool ${tool}`, () => {
    assertRefused(runGate({ missing: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target}`, () => {
    const r = runGate({ targets: TARGETS.filter((t) => t !== target) });
    assertRefused(r, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}

test("failing rustup", () => {
  assertRefused(runGate({ targets: null }), "cannot list installed Rust targets");
});

function pinRun(line) {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  writeFileSync(join(dir, "ci.yml"), `jobs:\n  a:\n    steps:\n      - ${line}\n`);
  return runGate({ env: { GATE_WORKFLOW_DIR: dir, GATE_PINS_ONLY: "1" } });
}

test("unpinned action fails the pin step", () => {
  const r = pinRun("uses: actions/checkout@v4");
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stdout.includes("not pinned"));
});

test("pinned action passes the pin step", () => {
  const r = pinRun(`uses: actions/checkout@${"a".repeat(40)} # v4.1.0`);
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.ok(r.stdout.includes("pins ok"));
});

test("folder without workflow passes the pin step", () => {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  const r = runGate({ env: { GATE_WORKFLOW_DIR: dir, GATE_PINS_ONLY: "1" } });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

// Exercise the actual release step in isolation, including its failure exit status.
function releaseRun(transform = () => {}) {
  const dir = mkdtempSync(join(tmpdir(), "gate-release-"));
  for (const name of ["CITATION.cff", ".zenodo.json"]) {
    writeFileSync(join(dir, name), readFileSync(resolve(name)));
  }
  transform(dir);
  const source = readFileSync(gate, "utf8");
  const step = source.match(/^step "release files: CITATION.cff and .zenodo.json"\n[\s\S]*?^PYRELEASE$/m);
  assert.ok(step, "release validation step exists");
  return spawnSync("/bin/bash", ["-euc", `step() { :; }\n${step[0]}`], {
    cwd: dir,
    encoding: "utf8",
  });
}

test("real release files pass with empty owner fields", () => {
  const r = releaseRun();
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

for (const name of ["CITATION.cff", ".zenodo.json"]) {
  test(`filled doi in ${name} fails release validation`, () => {
    const r = releaseRun((dir) => {
      const path = join(dir, name);
      const text = readFileSync(path, "utf8");
      writeFileSync(path, name.endsWith("json")
        ? JSON.stringify({ ...JSON.parse(text), doi: "assigned" })
        : `${text}\ndoi: "assigned"\n`);
    });
    assert.equal(r.status, 1, r.stdout + r.stderr);
    assert.match(r.stderr, /doi/);
  });
}
