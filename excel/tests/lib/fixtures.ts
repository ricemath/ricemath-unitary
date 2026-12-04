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
  return values.map((v): string => {
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  }).join(",");
}

export function table(file: URL): Record<string, string>[] {
  const [header, ...rows] = readFileSync(file, "utf8").trimEnd().split("\n").filter((l): boolean => !l.startsWith("#"));
  if (!header) throw new Error("missing fixture header");
  return rows.map((line): Record<string, string> => Object.fromEntries(header.split("\t").map((key, i): [string, string] => [key, line.split("\t")[i] ?? ""])));
}
