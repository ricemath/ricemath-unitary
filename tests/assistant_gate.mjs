// Copyright 2026 Kevin J. Rice
// Exercise the assistant gate with the source package and the native library it uses.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";

test("assistant gate imports the source package and checks examples and search", () => {
  const result = spawnSync(
    "bash",
    ["-eu", "-c", 'step() { :; }; . tools/gate.d/60-assistant.sh'],
    { encoding: "utf8", timeout: 50000 },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(
    result.stdout.match(/^assistant: good, \d+ functions, \d+ questions$/gm)?.length,
    2,
    result.stdout,
  );
});

test("installed wheel exposes assistant.json equal to the documentation", () => {
  const result = spawnSync(
    "target/wheel-venv/bin/python",
    [
      "-I",
      "-m",
      "pytest",
      "-q",
      "-p",
      "no:cacheprovider",
      "python/tests/test_assistant.py",
    ],
    { encoding: "utf8", timeout: 50000 },
  );
  assert.equal(result.status, 0, String(result.error ?? "") + result.stdout + result.stderr);
  assert.match(result.stdout, /1 passed/);
});
