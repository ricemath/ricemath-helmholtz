import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { decode, encode, readResults, readTable } from "./lib/fixtures.ts";

const resultsPath = process.env.RICEMATH_HELMHOLTZ_RESULTS;
assert.ok(resultsPath, "RICEMATH_HELMHOLTZ_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
const rows = await readResults(resultsPath);

type Value = number | number[][];
type Replay = (args: number[]) => Value;
function n(args: number[], index: number): number {
  const value = args[index];
  assert.ok(value !== undefined, `missing argument ${String(index)}`);
  return value;
}
function range(args: number[], start = 0, end = args.length): number[][] {
  return [args.slice(start, end)];
}
function record(tail: number, invoke: (slots: number[][], rest: number[]) => Value): Replay {
  return (args): Value => invoke(range(args, 0, -tail), args.slice(-tail));
}
const bindings: Readonly<Record<string, Replay>> = {
  alpha0: record(2, (r, a): Value => f.alpha0(r, n(a, 0), n(a, 1))),
  alphar: record(2, (r, a): Value => f.alphar(r, n(a, 0), n(a, 1))),
  power_terms: (a): Value => f.power_terms(range(a, 2), n(a, 0), n(a, 1)),
  gauss_terms: (a): Value => f.gauss_terms(range(a, 2), n(a, 0), n(a, 1)),
  nonanalytic_terms: (a): Value => f.nonanalytic_terms(range(a, 2), n(a, 0), n(a, 1)),
  ancillary_pressure: (a): Value => f.ancillary_pressure(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_liquid_density: (a): Value =>
    f.ancillary_liquid_density(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_vapor_density: (a): Value =>
    f.ancillary_vapor_density(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  density_pt: record(3, (r, a): Value => f.density_pt(r, n(a, 0), n(a, 1), n(a, 2))),
  saturation_p: record(4, (r, a): Value => f.saturation_p(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  surface_tension: (a): Value => f.surface_tension(range(a, 2), n(a, 0), n(a, 1)),
  surface_tension_dt: (a): Value => f.surface_tension_dt(range(a, 2), n(a, 0), n(a, 1)),
  ancillary_pressure_dt: (a): Value =>
    f.ancillary_pressure_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_liquid_density_dt: (a): Value =>
    f.ancillary_liquid_density_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_vapor_density_dt: (a): Value =>
    f.ancillary_vapor_density_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  sinh_cosh_terms: (a): Value => {
    const end = 2 + 2 * n(a, 1);
    return f.sinh_cosh_terms(range(a, 2, end), range(a, end), n(a, 0));
  },
  double_exp_terms: (a): Value => f.double_exp_terms(range(a, 2), n(a, 0), n(a, 1)),
  spinodal_densities: record(1, (r, a): Value => f.spinodal_densities(r, n(a, 0))),
  ancillary_temperature: (a): Value =>
    f.ancillary_temperature(range(a, 4), n(a, 0), n(a, 1), n(a, 2), n(a, 3)),
  saturation_p_from_ancillary: (a): Value => {
    const idealEnd = 13 + 2 * (n(a, 11) + n(a, 12));
    const fluidEnd =
      idealEnd + 3 + 5 * n(a, idealEnd) + 7 * n(a, idealEnd + 1) + 8 * n(a, idealEnd + 2);
    const pressureEnd = fluidEnd + 3 + 2 * n(a, fluidEnd + 2);
    const liquidEnd = pressureEnd + 1 + 2 * n(a, pressureEnd);
    return f.saturation_p_from_ancillary(
      range(a, 0, fluidEnd),
      range(a, fluidEnd + 3, pressureEnd),
      range(a, pressureEnd + 1, liquidEnd),
      range(a, liquidEnd),
      n(a, fluidEnd),
      n(a, fluidEnd + 1),
    );
  },
  state: record(2, (r, a): Value => f.state(r, n(a, 0), n(a, 1))),
  vaporization: record(3, (r, a): Value => f.vaporization(r, n(a, 0), n(a, 1), n(a, 2))),
  saturation_slopes: record(3, (r, a): Value => f.saturation_slopes(r, n(a, 0), n(a, 1), n(a, 2))),
  saturation_t: record(3, (r, a): Value => f.saturation_t(r, n(a, 0), n(a, 1), n(a, 2))),
  flash_pt: record(2, (r, a): Value => f.flash_pt(r, n(a, 0), n(a, 1))),
  flash_ph: record(4, (r, a): Value => f.flash_ph(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  flash_ps: record(4, (r, a): Value => f.flash_ps(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  flash_tq: record(4, (r, a): Value => f.flash_tq(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  flash_pq: record(5, (r, a): Value => f.flash_pq(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3), n(a, 4))),
  flash_trho: record(4, (r, a): Value => f.flash_trho(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  virial_b: record(1, (r, a): Value => f.virial_b(r, n(a, 0))),
  virial_c: record(1, (r, a): Value => f.virial_c(r, n(a, 0))),
  boyle_temperature: record(2, (r, a): Value => f.boyle_temperature(r, n(a, 0), n(a, 1))),
  virial_b_dt: record(1, (r, a): Value => f.virial_b_dt(r, n(a, 0))),
  joule_thomson_zero_density: record(1, (r, a): Value => f.joule_thomson_zero_density(r, n(a, 0))),
  joule_thomson_inversion_zero_density: record(2, (r, a): Value =>
    f.joule_thomson_inversion_zero_density(r, n(a, 0), n(a, 1)),
  ),
  state_derived: record(2, (r, a): Value => f.state_derived(r, n(a, 0), n(a, 1))),
};

await test("Given native results, when bound functions replay, then every bit or Excel error matches", async (context): Promise<void> => {
  const tables = new Map<string, string[][]>();
  for (const row of rows) {
    if (!tables.has(row.table)) tables.set(row.table, await readTable(row.table));
  }
  assert.equal((await readTable("fixtures/cases")).length, 43);
  const seen = new Set<string>();
  let replayed = 0;
  for (const row of rows) {
    const name = loaded.functionNames[row.functionId];
    assert.ok(name);
    assert.equal(tables.get(row.table)?.[row.line - 1]?.[0], name, row.label);
    const invoke = bindings[name];
    assert.ok(invoke, `missing custom function for ${name}`);
    seen.add(name);
    if (row.status === 0) {
      const value = invoke(row.args);
      assert.equal(encode(typeof value === "number" ? [value] : value.flat()), row.bits, row.label);
    } else {
      const kind = row.status & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): Value => invoke(row.args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.name === code &&
          (row.field === "-" || error.message.includes(row.field)),
        row.label,
      );
    }
    replayed++;
  }
  assert.deepEqual([...seen].sort(), Object.keys(bindings).sort());
  context.diagnostic(
    `Excel replay: ${String(replayed)} f64 lines with equal bits or mapped errors`,
  );
  assert.equal(replayed, rows.length, "every f64 R line must replay");
});

await test("Given bit fields, when decoded, then none stays empty and signed zero survives", (): void => {
  assert.deepEqual(decode("-"), []);
  assert.ok(Object.is(decode(encode([-0]))[0], -0));
  assert.throws((): number[] => decode("invalid"));
});

await test("Given an invalid phase, when density is requested, then VALUE precedes engine calls", (): void => {
  for (const phase of [NaN, Infinity, -1, 0.5, 3, 2 ** 53]) {
    assert.throws((): number => f.density_pt([], 1, 1, phase), { name: "#VALUE!" });
  }
  assert.ok(Object.isFrozen(f.PHASE));
});

// These wasm members have custom functions but no fixture rows, so the replay does not call them.
const notInExcel: Readonly<Record<string, string>> = {
  criticalPoint: "critical_point",
  saturationTFromAncillary: "saturation_t_from_ancillary",
  saturationTFromSpinodal: "saturation_t_from_spinodal",
  meltingPressure: "melting_pressure",
  meltingRange: "melting_range",
  sublimationPressure: "sublimation_pressure",
  waterConductivity: "water_conductivity",
  waterConductivityEnhanced: "water_conductivity_enhanced",
  waterViscosity: "water_viscosity",
  waterViscosityEnhanced: "water_viscosity_enhanced",
};

// These wasm members take component structs and term tables; a spreadsheet cell holds neither.
const notForCells: readonly string[] = [
  "reducingGerg",
  "reducingLj",
  "mixtureAlpha",
  "departure",
  "mixtureAlphaDeparture",
];

function coveredMembers(): string[] {
  return Object.keys(loaded.f64).filter(
    (member): boolean =>
      member !== "call" &&
      !(member in notInExcel) &&
      !notForCells.includes(member) &&
      // Cells carry binary64 numbers; bigint ratios and selectable precision use the JS API.
      !/(?:F32|Ratio|I64)$/.test(member),
  );
}

function checkCoverage(available: Readonly<Record<string, unknown>>, source: string): void {
  for (const member of coveredMembers()) {
    const name = member
      .replace(/([A-Z])([A-Z][a-z])/g, "$1_$2")
      .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
      .toLowerCase();
    assert.equal(typeof available[name], "function", `missing custom function for ${member}`);
    assert.ok(bindings[name], `missing replay for ${member}`);
    const ids = source.match(/@customfunction \w+/g) ?? [];
    assert.equal(
      ids.filter((id): boolean => id === `@customfunction ${name.toUpperCase()}`).length,
      1,
      `expected one custom function ID for ${member}`,
    );
  }
}

await test("Given every f64 member, when coverage runs, then each has one custom function", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  checkCoverage(f, source);
  for (const member of notForCells) {
    assert.ok(member in loaded.f64, `stale exclusion ${member}`);
  }
  for (const [member, name] of Object.entries(notInExcel)) {
    assert.ok(member in loaded.f64, `stale exclusion ${member}`);
    if (name.startsWith("HELM-MISSING-FUNCTIONS-")) {
      continue;
    }
    assert.equal(
      typeof (f as Readonly<Record<string, unknown>>)[name],
      "function",
      `${member} needs a custom function (no fixture rows, so no replay)`,
    );
  }
  for (const member of coveredMembers()) {
    const name = member
      .replace(/([A-Z])([A-Z][a-z])/g, "$1_$2")
      .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
      .toLowerCase();
    assert.throws(
      (): void => {
        checkCoverage({ ...f, [name]: undefined }, source);
      },
      (error: unknown): boolean =>
        error instanceof Error && error.message.includes(`missing custom function for ${member}`),
    );
  }
});
