import * as fns from "../src/functions.ts";

type Cell = number | boolean | number[][];
type Fn = (...args: Cell[]) => Cell;

/** Parse one worksheet formula such as the RY call of the guide and run it through the add-in code. */
export function evaluate(formula: string): Cell {
  let pos = 0;
  const text = formula.replace(/^=/, "");
  const skip = (): void => {
    while (text[pos] === " ") pos++;
  };
  const number = (): number => {
    const match = /^[-+]?[0-9.]+(?:[eE][-+]?[0-9]+)?/.exec(text.slice(pos));
    if (!match) throw new Error(`number expected at ${String(pos)} in ${formula}`);
    pos += match[0].length;
    return Number(match[0]);
  };
  const constant = (): number[][] => {
    pos++;
    const rows: number[][] = [[]];
    for (;;) {
      skip();
      rows[rows.length - 1]?.push(number());
      skip();
      const next = text[pos++];
      if (next === "}") return rows;
      if (next === ";") rows.push([]);
      else if (next !== ",") throw new Error(`bad array constant in ${formula}`);
    }
  };
  const value = (): Cell => {
    skip();
    if (text[pos] === "{") return constant();
    const name = /^UNITARY\.([A-Z0-9_]+)\(/.exec(text.slice(pos));
    if (!name?.[1]) return number();
    pos += name[0].length;
    const args: Cell[] = [];
    skip();
    if (text[pos] === ")") pos++;
    else
      for (;;) {
        args.push(value());
        skip();
        const next = text[pos++];
        if (next === ")") break;
        if (next !== ",") throw new Error(`bad argument list in ${formula}`);
      }
    const fn = (fns as unknown as Record<string, Fn | undefined>)[name[1].toLowerCase()];
    if (!fn) throw new Error(`unknown function ${name[1]}`);
    return fn(...args);
  };
  const result = value();
  if (pos !== text.length) throw new Error(`trailing text in ${formula}`);
  return result;
}

/** Show a result the way the guide shows it: 12 significant digits, rows split by semicolons. */
export function show(formula: string): string {
  try {
    const result = evaluate(formula);
    if (typeof result === "boolean") return result ? "TRUE" : "FALSE";
    if (typeof result === "number") return result.toPrecision(12);
    return result
      .map((row): string => row.map((x): string => x.toPrecision(12)).join(", "))
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    return error.message;
  }
}
