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

// The real python3 runs the standard-library checks; the stub answers only the pytest module probe.
const REAL_PYTHON = spawnSync("/bin/sh", ["-c", "command -v python3"], { encoding: "utf8" }).stdout.trim();

function script(name, installed) {
  if (name === "python3") {
    return `#!/bin/sh\nif [ "$1" = -c ]; then exit 0; fi\nexec ${REAL_PYTHON} "$@"\n`;
  }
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

// The wheels.yml publish check: the real file passes; a file without the publish job, or with an
// unpinned action, fails the gate.
function wheelsCopy(transform) {
  const dir = mkdtempSync(join(tmpdir(), "gate-wheels-"));
  const file = join(dir, "wheels.yml");
  writeFileSync(file, transform(readFileSync(resolve(".github/workflows/wheels.yml"), "utf8")));
  return file;
}

test("wheels.yml publish check passes on the real file", () => {
  const r = runGate({ env: { GATE_PINS_ONLY: "1" } });
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.ok(r.stdout.includes("wheels.yml publish job ok"));
});

test("wheels.yml without the publish job fails the check", () => {
  const file = wheelsCopy((text) => text.split(/^  publish:$/m)[0]);
  const r = runGate({ env: { GATE_WHEELS_YML: file, GATE_PINS_ONLY: "1" } });
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stderr.includes("job publish is missing"), r.stdout + r.stderr);
});

test("wheels.yml with an unpinned action fails the pin step", () => {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  const text = readFileSync(resolve(".github/workflows/wheels.yml"), "utf8")
    .replace("actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2", "actions/upload-artifact@v7");
  writeFileSync(join(dir, "wheels.yml"), text);
  const r = runGate({ env: { GATE_WORKFLOW_DIR: dir, GATE_PINS_ONLY: "1" } });
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stdout.includes("not pinned"), r.stdout + r.stderr);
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

for (const key of ["publication_date", "creator orcid", "title", "license"]) {
  test(`invalid Zenodo ${key} fails release validation`, () => {
    const r = releaseRun((dir) => {
      const path = join(dir, ".zenodo.json");
      const metadata = JSON.parse(readFileSync(path, "utf8"));
      if (key === "creator orcid") metadata.creators[0].orcid = "assigned";
      else metadata[key] = "invalid";
      writeFileSync(path, JSON.stringify(metadata));
    });
    assert.equal(r.status, 1, r.stdout + r.stderr);
    assert.ok(r.stderr.includes(key), r.stderr);
  });
}

for (const key of ["orcid", "date-released"]) {
  test(`filled CFF ${key} fails release validation`, () => {
    const r = releaseRun((dir) => {
      const path = join(dir, "CITATION.cff");
      writeFileSync(path, `${readFileSync(path, "utf8")}\n${key}: "assigned"\n`);
    });
    assert.equal(r.status, 1, r.stdout + r.stderr);
    assert.ok(r.stderr.includes(key), r.stderr);
  });
}

test("explicitly empty CFF owner fields pass release validation", () => {
  const r = releaseRun((dir) => {
    const path = join(dir, "CITATION.cff");
    writeFileSync(path, `${readFileSync(path, "utf8")}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
  });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

test("CI runs setup, prerequisites and gate on pushes and pull requests", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(workflow, /rustup default 1\.100\.1/);
  assert.ok(!workflow.includes("dtolnay/rust-toolchain"));
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n          cache: false/);
  assert.match(workflow, /- run: bash \.github\/workflows\/gate-setup\.sh\n      - run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n      - run: nice -n 10 tools\/gate\.sh/);
  const actions = [...workflow.matchAll(/uses: (.*)/g)].map((match) => match[1]);
  assert.equal(actions.length, 3);
  for (const action of actions) {
    assert.match(action, /^actions\/[a-z-]+@[0-9a-f]{40} # v[0-9.]+$/);
  }
});

// Exercise the crates.io package step with a stub cargo that prints a file list.
const packageList = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], { encoding: "utf8" });

function packageRun(list, exitCode = 0) {
  const dir = mkdtempSync(join(tmpdir(), "gate-package-"));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  writeFileSync(join(dir, "list.txt"), list);
  writeFileSync(join(bin, "cargo"), `#!/bin/sh\ncat '${join(dir, "list.txt")}'\nexit ${exitCode}\n`);
  chmodSync(join(bin, "cargo"), 0o755);
  const source = readFileSync(gate, "utf8");
  const step = source.match(/^step "crates\.io package: file list and size"\n[\s\S]*?^PYPACKAGE$/m);
  assert.ok(step, "crates.io package step exists");
  return spawnSync("/bin/bash", ["-euc", `step() { :; }\n${step[0]}`], {
    cwd: dir,
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    encoding: "utf8",
  });
}

test("package list of this repository passes the crates.io step", () => {
  assert.equal(packageList.status, 0, packageList.stderr);
  const r = packageRun(packageList.stdout);
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stdout, /^crates\.io package ok: \d+ files, archive \d+ bytes$/m);
});

test("extra path fails the crates.io step and is named", () => {
  const r = packageRun(`${packageList.stdout}tools/gate.sh\n`);
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stderr.includes("path not allowed in the package: tools/gate.sh"), r.stderr);
});

test("missing LICENSE-MIT fails the crates.io step", () => {
  const list = packageList.stdout.split("\n").filter((line) => line !== "LICENSE-MIT").join("\n");
  const r = packageRun(list);
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stderr.includes("LICENSE-MIT"), r.stderr);
});

test("failing cargo fails the crates.io step", () => {
  const r = packageRun("src/lib.rs\n", 1);
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.ok(r.stderr.includes("cargo package --list failed"), r.stderr);
});

test("release workflow publishes on tags only, with trusted publishing", () => {
  const workflow = readFileSync(resolve(".github/workflows/release.yml"), "utf8");
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\n/m);
  assert.ok(!workflow.includes("secrets."));
  assert.ok(!workflow.includes("pull_request"));
  assert.match(workflow, /^# This file has never run\./);
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, "job publish-crate exists");
  assert.ok(!check.includes("id-token"));
  assert.equal(publish.match(/id-token: write/g).length, 1);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(check, /- run: bash \.github\/workflows\/gate-setup\.sh\n      - run: nice -n 10 tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo publish --dry-run --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /https:\/\/index\.crates\.io\/ri\/ce\/ricemath-unitary/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6\n        if: steps\.exists\.outputs\.found == 'false'\n        id: auth/);
  assert.match(publish, /- if: steps\.exists\.outputs\.found == 'false'\n        run: cargo publish --locked\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  const actions = [...workflow.matchAll(/uses: (.*)/g)].map((match) => match[1]);
  assert.equal(actions.length, 5);
  for (const action of actions) assert.match(action, /^[a-z-]+\/[a-z-]+@[0-9a-f]{40} # v[0-9.]+$/);
});
