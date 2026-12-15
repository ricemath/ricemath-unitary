// Exercise the ARM64 prerequisite checks without the installed cross tools.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const gate = readFileSync("tools/gate.sh", "utf8");
const helpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("\nfor tool"));
const checks = gate.slice(
  gate.indexOf("# Keep the pin-only check"),
  gate.indexOf("export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER"),
);
assert.ok(checks.includes("require_tool") && checks.includes("require_target"));

function run(missing = "", emulator = "qemu-aarch64") {
  return spawnSync(
    "/bin/bash",
    [
      "-euc",
      `
command() {
  [ "$1" = -v ] || exit 92
  [ "$2" != "$1" ] || exit 93
  [ "$2" != "$MISSING" ] && case "$2" in
    qemu-aarch64|qemu-aarch64-static) [ "$2" = "$EMULATOR" ] ;;
    aarch64-linux-gnu-gcc) return 0 ;;
    *) exit 94 ;;
  esac
}
rustup() {
  [ "$MISSING" = aarch64-unknown-linux-gnu ] || printf '%s\\n' aarch64-unknown-linux-gnu
}
${helpers}
${checks}
printf '%s\\n' "$QEMU_AARCH64"
`,
    ],
    { encoding: "utf8", env: { ...process.env, MISSING: missing, EMULATOR: emulator } },
  );
}

for (const emulator of ["qemu-aarch64", "qemu-aarch64-static"]) {
  test(`Given ${emulator}, when prerequisites run, then it is selected`, () => {
    const r = run("", emulator);
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.equal(r.stdout.trim(), emulator);
  });
}

for (const missing of ["qemu-aarch64", "aarch64-linux-gnu-gcc", "aarch64-unknown-linux-gnu"]) {
  test(`Given missing ${missing}, when prerequisites run, then the gate fails by name`, () => {
    const r = run(missing, missing === "qemu-aarch64" ? "" : "qemu-aarch64");
    assert.equal(r.status, 1, r.stdout + r.stderr);
    assert.ok(r.stderr.includes(missing), r.stderr);
    assert.ok(!r.stdout.includes("SKIPPED"), r.stdout);
  });
}
