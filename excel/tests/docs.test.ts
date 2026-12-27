import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const document = (): string => readFileSync(new URL("docs/excel.md", root), "utf8");

function block(doc: string, language: string): string {
  const marker = "<!-- expected output of excel/examples/example.ts -->";
  const start = doc.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(doc.slice(start));
  assert.ok(match?.[1], `${language} example block is missing`);
  return match[1];
}

function equalLines(actual: string, expected: string): void {
  const found = actual.split("\n");
  const wanted = expected.split("\n");
  for (let i = 0; i < Math.max(found.length, wanted.length); i++) {
    assert.equal(found[i], wanted[i], `example output line ${String(i + 1)}`);
  }
}

await test("Given the guide, when checked, then every function and required section is documented", (): void => {
  const doc = document();
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(doc.includes(`\`UNITARY.${id}\``), id);
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example source",
  ])
    assert.ok(doc.includes(`## ${section}\n`), section);
  assert.match(doc, /by hand on your computer/);
  assert.ok(!doc.includes("TO" + "DO"));
});

await test("Given the example source, when compared, then the guide contains it exactly", (): void => {
  equalLines(
    block(document(), "ts"),
    readFileSync(new URL("excel/examples/example.ts", root), "utf8"),
  );
});

await test("Given the wasm module, when the example runs, then its output equals the guide", (): void => {
  const wasm = process.env.RICEMATH_UNITARY_WASM;
  assert.ok(wasm, "RICEMATH_UNITARY_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", new URL("excel/examples/example.ts", root).pathname, wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, block(document(), "text"));
});

await test("Given one changed output line, when compared, then the failure names that line", (): void => {
  const doc = document();
  const original = block(doc, "text");
  const lines = original.split("\n");
  lines[2] = "changed result";
  const changed = doc.replace(original, lines.join("\n"));
  assert.throws((): void => {
    equalLines(original, block(changed, "text"));
  }, /example output line 3/);
});
