import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/unitary.js";
import { setEngine } from "../src/engine.ts";
import {
  ry,
  zyz_angles,
  makhlin_from_weyl,
  process_fidelity,
  diamond_distance_from_phases,
  unitarity_defect,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

type Cell = number | number[][];
function show(formula: string, calculate: () => Cell): void {
  try {
    const result = calculate();
    const value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row): string => row.map((x): string => x.toPrecision(12)).join(", "))
            .join("; ");
    console.log(`${formula} | ${value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (rows separated by ;)");
show("=UNITARY.RY(0.5)", (): Cell => ry(0.5));
show("=UNITARY.ZYZ_ANGLES(UNITARY.RY(0.5))", (): Cell => zyz_angles(ry(0.5)));
show("=UNITARY.MAKHLIN_FROM_WEYL({0,0,0})", (): Cell => makhlin_from_weyl([[0, 0, 0]]));
show("=UNITARY.PROCESS_FIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5))", (): Cell =>
  process_fidelity(2, ry(0), ry(0.5)),
);
show("=UNITARY.DIAMOND_DISTANCE_FROM_PHASES({0,0.5})", (): Cell =>
  diamond_distance_from_phases([[0, 0.5]]),
);
show("=UNITARY.UNITARITY_DEFECT(17,{1,0})", (): Cell => unitarity_defect(17, [[1, 0]]));
show("=UNITARY.ZYZ_ANGLES({1})", (): Cell => zyz_angles([[1]]));
