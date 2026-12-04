import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const requireValue = (ok, message) => {
  if (!ok) throw new Error(message);
};
const shape = (type) => {
  requireValue(/^(number|boolean|string)(\[\]\[\])?$/.test(type), `Unsupported type ${type}`);
  return { type: type.split("[")[0], dimensionality: type.includes("[") ? "matrix" : "scalar" };
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([\w[\]]+)/g,
    )) {
      const [, comment, name, args, result] = match;
      const lines = comment.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const tag = lines.find((line) => line.startsWith("@customfunction "));
      if (!tag) continue;
      const id = tag.slice(16).trim();
      const firstTag = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, firstTag).join(" ").trim();
      requireValue(description, `${name}: missing description`);
      const parameters = args
        ? args.split(",").map((arg) => {
            const [parameter, type] = arg.trim().split(/:\s*/);
            const text = lines
              .find((line) => line.startsWith(`@param ${parameter} `))
              ?.slice(parameter.length + 8)
              .trim();
            requireValue(text, `${name}: missing @param ${parameter} text`);
            return { name: parameter, description: text, ...shape(type) };
          })
        : [];
      requireValue(!functions.some((f) => f.id === id), `${name}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  requireValue(functions.length, "No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata(),
    text = `${JSON.stringify(data, null, 2)}\n`;
  const path = resolve(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    return;
  }
  const expected = text.split("\n"),
    actual = existsSync(path) ? readFileSync(path, "utf8").split("\n") : [];
  let id = data.functions[0].id;
  for (let i = 0; i < Math.max(expected.length, actual.length); i++) {
    const found = expected[i]?.match(/"id": "([^"]+)"/);
    if (found) id = found[1];
    requireValue(expected[i] === actual[i], `${id}: functions.json differs at line ${i + 1}`);
  }
}
// A strict XML subset for this manifest: no DTDs, external entities or processing instructions.
function xml(text) {
  const stack = [],
    nodes = [];
  let end = 0,
    roots = 0;
  for (const token of text.matchAll(/<!--[\s\S]*?-->|<\?xml\s[^?]*\?>|<[^>]*>|[^<]+/g)) {
    requireValue(token.index === end, "Malformed XML");
    end += token[0].length;
    const value = token[0];
    if (value.startsWith("<!--")) {
      requireValue(!value.slice(4, -3).includes("--"), "Malformed XML comment");
      continue;
    }
    if (value.startsWith("<?xml")) {
      requireValue(token.index === 0, "Misplaced XML declaration");
      continue;
    }
    if (!value.startsWith("<")) {
      requireValue(stack.length || !value.trim(), "XML text outside root");
      requireValue(
        !/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(value),
        "Bad XML entity",
      );
      if (stack.length) stack.at(-1).text += value.trim();
      continue;
    }
    if (value.startsWith("</")) {
      requireValue(
        /^<\/[\w:.-]+\s*>$/.test(value) && stack.pop()?.name === value.slice(2, -1).trim(),
        "Mismatched XML tag",
      );
      continue;
    }
    const tag = value.match(
      /^<([A-Za-z_][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*\/?>$/,
    );
    requireValue(tag, "Malformed XML element");
    const attrs = {};
    for (const a of tag[2].matchAll(/([A-Za-z_][\w:.-]*)\s*=\s*(["'])(.*?)\2/g)) {
      requireValue(!(a[1] in attrs), "Duplicate XML attribute");
      requireValue(
        !/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(a[3]),
        "Bad XML attribute entity",
      );
      attrs[a[1]] = a[3];
    }
    const node = { name: tag[1], attrs, text: "" };
    nodes.push(node);
    if (!stack.length) roots++;
    if (!value.endsWith("/>")) stack.push(node);
  }
  requireValue(end === text.length && !stack.length && roots === 1, "Incomplete XML");
  return nodes;
}
const resources = new Map([
  ["/excel/src/functions.html", "excel/src/functions.html"],
  ["/excel/src/register.js", "excel/src/register.ts"],
  ["/excel/generated/functions.json", "excel/generated/functions.json"],
]);
function checkManifest() {
  const nodes = xml(read("excel/manifest.xml"));
  const text = (name) => nodes.find((n) => n.name === name)?.text;
  requireValue(
    /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(text("Id") ?? ""),
    "Invalid GUID Id",
  );
  requireValue(
    text("Version") === `${JSON.parse(read("excel/package.json")).version}.0`,
    "Wrong Version",
  );
  requireValue(
    nodes.some(
      (n) =>
        n.name === "bt:String" &&
        nodes.some((r) => r.name === "Namespace" && r.attrs.resid === n.attrs.id) &&
        n.attrs.DefaultValue === "UNITARY",
    ),
    "Wrong namespace UNITARY",
  );
  for (const n of nodes) {
    if (n.name === "bt:Url" || (n.name === "SourceLocation" && n.attrs.DefaultValue)) {
      const value = n.attrs.DefaultValue;
      const url = new URL(value),
        source = resources.get(url.pathname);
      requireValue(
        url.origin === "https://localhost:3000" &&
          !url.search &&
          !url.hash &&
          source &&
          existsSync(resolve(root, source)),
        `Missing manifest resource ${value}`,
      );
    }
    if (n.attrs.resid)
      requireValue(
        nodes.some((r) => r.attrs.id === n.attrs.resid),
        `Missing resource ${n.attrs.resid}`,
      );
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  const copy = (from, to = from) => {
    mkdirSync(dirname(resolve(dest, to)), { recursive: true });
    copyFileSync(resolve(root, from), resolve(dest, to));
  };
  for (const source of [
    "wasm/js/unitary.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(source);
  const wasm = "target/wasm/ricemath_unitary_wasm.wasm";
  if (existsSync(resolve(root, wasm))) copy(wasm, "excel/src/ricemath_unitary_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  requireValue(!extra.length, "Too many arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
