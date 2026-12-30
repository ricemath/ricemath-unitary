// Regression tests of the gate prerequisite block and the workflow pin check.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const gate = resolve("tools/gate.sh");
const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cobc", "cppcheck", "dotnet", "fpm", "g++", "gcc", "gfortran", "go", "gofumpt", "goimports",
  "golangci-lint", "java", "javac", "javadoc", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl",
  "perlcritic", "perltidy", "podchecker", "prove", "python3", "ruff", "rustup", "staticcheck",
  "tsc", "wine", "x86_64-w64-mingw32-gcc", "R", "Rscript",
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

test("CI gate job runs in the shared image with a full checkout", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/m);
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c\n/);
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
  assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
  assert.match(workflow, /- run: bash \.github\/workflows\/gate-setup\.sh\n      - run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n      - run: nice -n 10 tools\/gate\.sh\n?$/);
  assert.ok(!/rustup|setup-node|setup-go|setup-python|apt-get|dtolnay/.test(workflow), "no tool installation in ci.yml");
  const actions = [...workflow.matchAll(/uses: (.*)/g)].map((match) => match[1]);
  assert.equal(actions.length, 1);
});

test("CI image digest pin is a 64-digit sha256 and not a tag", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8");
  assert.doesNotMatch(workflow, /ricemath-gate:(latest|[a-z0-9.-]+)\b/);
  assert.match(workflow, /ricemath-gate@sha256:[0-9a-f]{64}/);
});

test("CI gate job with a tag image instead of the digest fails the check", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8").replace(/@sha256:[0-9a-f]{64}/, ":latest");
  assert.throws(() => assert.match(workflow, /ricemath-gate@sha256:[0-9a-f]{64}/));
});

test("CI gate job with a shallow checkout fails the check", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8").replace("fetch-depth: 0", "fetch-depth: 1");
  assert.throws(() => assert.match(workflow, /fetch-depth: 0\n/));
});

test("CI gate job without the safe.directory line fails the check", () => {
  const workflow = readFileSync(resolve(".github/workflows/ci.yml"), "utf8").replace(/      - run: git config.*\n/, "");
  assert.throws(() => assert.match(workflow, /safe\.directory/));
});

test("gate-setup.sh installs no tool and fetches only the lockfiles", () => {
  const source = readFileSync(resolve(".github/workflows/gate-setup.sh"), "utf8");
  for (const word of ["sudo", "apt", "apt-get", "rustup", "npm", "pip", "go install", "install", "snap", "curl", "wget"]) {
    assert.ok(!new RegExp(`(^|[\\s;|&(])${word.replace(" ", "\\s+")}(\\s|$)`, "m").test(source), `setup must not run ${word}`);
  }
  assert.match(source, /cargo fetch --locked --manifest-path/);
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

function checkRelease(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.ok(!workflow.includes("pull_request"));
  assert.ok(!workflow.includes("secrets."), "no secrets. reference");
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, "job publish-crate exists");
  const publishStep = "      - run: cargo publish --locked\n        if: steps.exists.outputs.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}";
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN:/g)?.length, 1, "one token source");
  assert.ok(publish.includes(publishStep), "token only in env of the cargo publish step");
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n/m);
  assert.ok(!check.includes("id-token"), "id-token only in publish-crate");
  assert.ok(!check.includes("tools/gate.sh"), "check job does not run tools/gate.sh");
  assert.match(check, /- run: cargo package --locked/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-unitary/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const actions = [...workflow.matchAll(/uses: (.*)/g)].map((match) => match[1]);
  assert.equal(actions.length, 8);
  for (const action of actions) assert.match(action, /^[a-z0-9-]+\/[a-z0-9-]+@[0-9a-f]{40} # (v[0-9.]+|stable)$/);
}

const RELEASE = () => readFileSync(resolve(".github/workflows/release.yml"), "utf8");

test("release workflow publishes on tags only, with trusted publishing", () => {
  checkRelease(RELEASE());
});

test("release workflow with a stored secret token fails the check", () => {
  const w = RELEASE().replace("          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}", "          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}");
  assert.throws(() => checkRelease(w));
});

test("release workflow with a secret token in a second step fails the check", () => {
  const w = `${RELEASE()}      - run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
  assert.throws(() => checkRelease(w));
});

test("release workflow with id-token in the check job fails the check", () => {
  const w = RELEASE().replace("  check:\n    runs-on: ubuntu-24.04\n    steps:\n", "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      contents: read\n      id-token: write\n    steps:\n");
  assert.throws(() => checkRelease(w));
});

test("release workflow without the crates-io environment fails the check", () => {
  const w = RELEASE().replace("    environment: crates-io\n", "");
  assert.throws(() => checkRelease(w));
});

// Given the offline gate, when setup runs, then every lockfile is fetched.
function runSetup(source = readFileSync(resolve(".github/workflows/gate-setup.sh"), "utf8"), locks = ["Cargo.lock", "python/pyo3/Cargo.lock"], { cargoExit = 0, gitExit = 0 } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "gate-setup-"));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  // Installers print their arguments so tests need no network or system changes.
  for (const tool of ["sudo", "rustup", "python3", "go", "npm", "cargo"]) {
    const path = join(bin, tool);
    writeFileSync(path, `#!/bin/bash\nprintf '%s' '${tool}'\nprintf ' <%s>' "$@"\nprintf '\\n'\n`);
    if (tool === "cargo") {
      writeFileSync(path, `#!/bin/bash\nprintf '%s' cargo\nprintf ' <%s>' "$@"\nprintf '\\n'\nexit ${cargoExit}\n`);
    }
    chmodSync(path, 0o755);
  }
  writeFileSync(join(bin, "git"), `#!/bin/bash\nprintf '%s\\0' ${locks.map((p) => `'${p.replaceAll("'", "'\\''")}'`).join(" ")}\nexit ${gitExit}\n`);
  chmodSync(join(bin, "git"), 0o755);
  return spawnSync("/bin/bash", ["-c", source], {
    env: { ...process.env, HOME: dir, PATH: `${bin}:${process.env.PATH}` },
    encoding: "utf8",
  });
}

function assertFetched(result, locks) {
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const lock of locks) {
    const manifest = lock.replace(/Cargo\.lock$/, "Cargo.toml");
    assert.ok(result.stdout.includes(`cargo <fetch> <--locked> <--manifest-path> <${manifest}>`),
      `missing locked fetch for ${manifest}\n${result.stdout}`);
  }
}

test("setup fetches root and standalone pyo3 lockfiles before the offline gate", () => {
  assertFetched(runSetup(), ["Cargo.lock", "python/pyo3/Cargo.lock"]);
});

test("setup discovers a new lockfile with spaces in its path", () => {
  const locks = ["Cargo.lock", "python/pyo3/Cargo.lock", "another package/Cargo.lock"];
  assertFetched(runSetup(undefined, locks), locks);
});

test("setup fetches every tracked Cargo.lock in this repository", () => {
  const r = spawnSync("git", ["ls-files", "-z", "--", "Cargo.lock", "**/Cargo.lock"], { encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
  const locks = r.stdout.split("\0").filter(Boolean);
  assert.ok(locks.includes("python/pyo3/Cargo.lock"));
  assertFetched(runSetup(undefined, locks), locks);
});

test("setup stops when a locked fetch fails", () => {
  const r = runSetup(undefined, undefined, { cargoExit: 73 });
  assert.equal(r.status, 73, r.stdout + r.stderr);
});

test("setup stops when lockfile discovery fails", () => {
  const r = runSetup(undefined, undefined, { gitExit: 74 });
  assert.equal(r.status, 74, r.stdout + r.stderr);
});

// release-ci.yml: each of the three jobs tests the unpacked package of the core crate.
function releaseJobs() {
  const text = readFileSync(resolve(".github/workflows/release-ci.yml"), "utf8");
  const at = (name) => text.indexOf(`\n  ${name}:\n`);
  const [native, musl, emulated] = [at("native"), at("musl"), at("emulated")];
  assert.ok(native > 0 && musl > native && emulated > musl, "jobs native, musl and emulated in this order");
  return { native: text.slice(native, musl), musl: text.slice(musl, emulated), emulated: text.slice(emulated) };
}

for (const job of ["native", "musl", "emulated"]) {
  test(`release-ci ${job} job tests the unpacked package`, () => {
    const body = releaseJobs()[job];
    assert.match(body, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(body, /tar -xzf/);
  });
}

for (const job of ["native", "musl"]) {
  test(`release-ci ${job} job checks for exactly one .crate file`, () => {
    assert.match(releaseJobs()[job], /expected exactly one \.crate file/);
  });
}

test("release-ci native job converts the Windows path with cygpath", () => {
  assert.match(releaseJobs().native, /RUNNER_OS" = Windows \]; then pkg_dir="\$\(cygpath -u "\$pkg_dir"\)"/);
});
