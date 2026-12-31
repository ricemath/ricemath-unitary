// Source-package regression checks for the shared number crate.
// Copyright (c) 2026 Kevin J. Rice
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const check = gate.split("<<'PYSDIST'\n")[1]?.split("\nPYSDIST")[0];
assert.ok(check, "the gate must retain its source-package check");

// Exercise the actual gate check against tiny temporary archives, without building Rust.
const harness = `
import io, json, pathlib, subprocess, sys, tarfile, tempfile
case = json.loads(sys.argv[1])
licences = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
files = ["Cargo.lock", "python/pyo3/Cargo.lock", "src/lib.rs",
         "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
         "vendor/generated/num-core/Cargo.toml", "vendor/generated/num-core/src/lib.rs",
         *licences, *("vendor/generated/num-core/" + name for name in licences)]
files = [name for name in files if name not in case.get("remove", [])]
files += case.get("add", [])
with tempfile.TemporaryDirectory() as work:
    root = pathlib.Path(work)
    (root / "python").mkdir()
    for name in licences:
        if name not in case.get("unrestored", []):
            (root / "python" / name).touch()
    folder = root / "sdist"
    folder.mkdir()
    with tarfile.open(folder / "package.tar.gz", "w:gz") as archive:
        for name in files:
            member = tarfile.TarInfo("package/" + name)
            archive.addfile(member, io.BytesIO())
    result = subprocess.run([sys.executable, "-I", "-", str(folder)],
                            input=sys.stdin.read(), text=True, cwd=root,
                            capture_output=True, check=False)
    print(result.stdout, end="")
    print(result.stderr, end="", file=sys.stderr)
    sys.exit(result.returncode)
`;

function runCase(change) {
  const result = spawnSync(
    "python3",
    ["-I", "-c", harness, JSON.stringify(change)],
    {
      input: check,
      encoding: "utf8",
      timeout: 5000,
    },
  );
  assert.ifError(result.error);
  return result;
}

test("Given two crates, when checking their source package, then both licence sets pass", () => {
  const result = runCase({});
  assert.equal(result.status, 0, result.stderr);
});

test("Given a missing crate licence, when another path replaces it, then checking fails", () => {
  for (const path of ["LICENSE-MIT", "vendor/generated/num-core/NOTICE"]) {
    const result = runCase({
      remove: [path],
      add: ["other/" + path.split("/").at(-1)],
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /licence counts/);
    assert.ok(result.stderr.includes(path));
  }
});

test("Given duplicate licences, when checking their source package, then checking fails", () => {
  for (const path of [
    "LICENSE-MIT",
    "vendor/generated/num-core/NOTICE",
    "python/LICENSE-APACHE",
  ]) {
    const result = runCase({ add: [path] });
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(path));
  }
});

test("Given missing number-crate sources, when checking their source package, then checking fails", () => {
  for (const path of [
    "vendor/generated/num-core/Cargo.toml",
    "vendor/generated/num-core/src/lib.rs",
  ]) {
    const result = runCase({ remove: [path] });
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(path));
  }
});

test("Given a built library, when checking the source package, then checking fails", () => {
  for (const suffix of ["so", "dylib", "dll", "a", "lib", "pyd"]) {
    const result = runCase({ add: ["python/library." + suffix] });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /built files \['package\/python\/library\./);
  }
});

test("Given unrestored Python licences, when checking the source package, then checking fails", () => {
  const result = runCase({ unrestored: ["NOTICE"] });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /not restored \['NOTICE'\]/);
});
