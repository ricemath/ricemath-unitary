import { KIND, UnitaryError } from "../../wasm/js/unitary.js";
import type { Unitary } from "../../wasm/js/unitary.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Unitary | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Unitary): void {
  current = value;
}

export function engine(): Unitary {
  if (!current) throw new Error("Unitary engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof UnitaryError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
