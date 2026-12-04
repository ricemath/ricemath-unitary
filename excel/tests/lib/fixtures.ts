import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

export function values(hex: string): number[] {
  if (hex === "-") return [];
  return hex.split(",").map((s): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${s}`));
    return view.getFloat64(0);
  });
}

export function bits(values: number[]): string {
  const view = new DataView(new ArrayBuffer(8));
  return values
    .map((v): string => {
      view.setFloat64(0, v);
      return view.getBigUint64(0).toString(16).padStart(16, "0");
    })
    .join(",");
}

export function table(file: URL): Record<string, string>[] {
  const lines = readFileSync(file, "utf8").trimEnd().split("\n");
  const first = lines.findIndex((l): boolean => !l.startsWith("#"));
  const header = lines[first];
  if (!header) throw new Error("missing fixture header");
  return lines
    .slice(first + 1)
    .map((line, i): Record<string, string> => ({
      ...Object.fromEntries(
        header.split("\t").map((key, j): [string, string] => [key, line.split("\t")[j] ?? ""]),
      ),
      line: String(first + i + 2),
    }))
    .filter((row): boolean => !(row.function ?? "").startsWith("#"));
}

export function extendedResults(): string {
  const result = spawnSync(
    new URL("../../../target/debug/examples/fixture_results", import.meta.url).pathname,
    ["--excel"],
    { encoding: "utf8" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr);
  return result.stdout;
}
