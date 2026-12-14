import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { setEngine } from "../src/engine.ts";
import { load } from "../../wasm/js/unitary.js";
import { show } from "./page_eval.ts";

const root = new URL("../../", import.meta.url);
const page = readFileSync(new URL("docs/excel.md", root), "utf8");
const wasm = process.env.RICEMATH_UNITARY_WASM;
assert.ok(wasm, "RICEMATH_UNITARY_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));

const functionsPart = page.split("\n## Functions\n")[1]?.split("\n## Errors\n")[0] ?? "";
const sections = functionsPart.split(/^### /m).slice(1);
const labels = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];

await test("Given the functions, when read, then each section has the seven labels", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(sections.length, metadata.functions.length);
  for (const { id } of metadata.functions) {
    const section = sections.find((s): boolean => s.startsWith(`\`UNITARY.${id}\`\n`));
    assert.ok(section, `no section for ${id}`);
    for (const label of labels) assert.ok(section.includes(`**${label}:**`), `${id}: ${label}`);
  }
});

await test("Given each example in the guide, when replayed, then the result equals the page", (): void => {
  let count = 0;
  for (const section of sections) {
    const match = /\*\*Example:\*\*\n\n```text\n([\s\S]*?)```/.exec(section);
    assert.ok(match?.[1], `example missing in ${section.split("\n")[0] ?? ""}`);
    for (const line of match[1].split("\n").filter((l): boolean => l !== "")) {
      const at = line.indexOf(" | ");
      assert.ok(at > 0, `bad example line ${line}`);
      assert.equal(show(line.slice(0, at)), line.slice(at + 3), line.slice(0, at));
      count++;
    }
  }
  assert.ok(count >= sections.length);
});
