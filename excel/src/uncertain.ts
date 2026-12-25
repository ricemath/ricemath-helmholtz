import { HelmholtzError } from "../../wasm/js/helmholtz.js";
import type { UncertainResult } from "../../wasm/js/helmholtz.js";
import { call, engine, fail } from "./engine.ts";

/** One row: value, std_dev, note. The note is empty or the near_limit warning. */
type Row = (number | string)[][];
type Deviation = readonly [label: string, cell: unknown];

/** An empty cell counts as 0; a negative, infinite or NaN cell is a refused call. */
function deviation(label: string, cell: unknown): number {
  const cells: unknown[] = Array.isArray(cell) ? (cell as unknown[]).flat() : [cell];
  let largest = 0;
  for (const item of cells) {
    const value = item === null || item === undefined || item === "" ? 0 : item;
    if (typeof value !== "number" || !(value >= 0 && value <= Number.MAX_VALUE)) {
      throw fail("#NUM!", `std_dev of ${label} is negative, infinite or NaN`);
    }
    largest = Math.max(largest, value);
  }
  return largest;
}

/**
 * Run a measured call. The core library carries the deviation of the last input (t) only, so a
 * deviation other than 0 for another input is refused with its name.
 */
function measured(deviations: readonly Deviation[], run: (stdDev: number) => UncertainResult): Row {
  const values = deviations.map(([label, cell]): number => deviation(label, cell));
  const last = values.length - 1;
  for (const [i, value] of values.entries()) {
    const label = deviations[i]?.[0] ?? "";
    if (i !== last && value > 0) {
      throw fail("#VALUE!", `std_dev of ${label}: only the deviation of t is carried; use 0 here`);
    }
  }
  return call((): Row => {
    try {
      const result = run(values[last] ?? 0);
      const warning = result.warnings[0];
      return [[result.value, result.stdDev, warning ? `near_limit: ${warning.input}` : ""]];
    } catch (error) {
      if (error instanceof HelmholtzError && error.code === "unavailable") {
        throw fail("#N/A", `unavailable: ${error.message}`);
      }
      throw error;
    }
  });
}

/**
 * Ancillary pressure with a standard deviation of t: a row of value, std_dev and note.
 * @customfunction ANCILLARY_PRESSURE_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param p_crit Critical pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param p_crit_sd Standard deviation of p_crit in Pa; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: pressure in Pa, std_dev in Pa, note.
 */
export function ancillary_pressure_u(
  terms: number[][],
  t_crit: number,
  p_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  p_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["p_crit", p_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryPressure(t_crit, p_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Ancillary liquid density with a standard deviation of t: a row of value, std_dev and note.
 * @customfunction ANCILLARY_LIQUID_DENSITY_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param rho_crit_sd Standard deviation of rho_crit; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: density in mol/m^3, std_dev in mol/m^3, note.
 */
export function ancillary_liquid_density_u(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  rho_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["rho_crit", rho_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryLiquidDensity(t_crit, rho_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Ancillary vapor density with a standard deviation of t: a row of value, std_dev and note.
 * @customfunction ANCILLARY_VAPOR_DENSITY_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param rho_crit_sd Standard deviation of rho_crit; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: density in mol/m^3, std_dev in mol/m^3, note.
 */
export function ancillary_vapor_density_u(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  rho_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["rho_crit", rho_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryVaporDensity(t_crit, rho_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Surface tension with a standard deviation of t: a row of value, std_dev and note.
 * @customfunction SURFACE_TENSION_U
 * @param terms n in N/m, dimensionless exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: surface tension in N/m, std_dev in N/m, note.
 */
export function surface_tension_u(
  terms: number[][],
  t_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.surfaceTension(t_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Temperature slope of surface tension with a standard deviation of t: value, std_dev, note.
 * @customfunction SURFACE_TENSION_DT_U
 * @param terms n in N/m and exponent t, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: slope in N/(m K), std_dev in N/(m K), note.
 */
export function surface_tension_dt_u(
  terms: number[][],
  t_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.surfaceTensionDt(t_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Slope of the ancillary pressure with a standard deviation of t: value, std_dev, note.
 * @customfunction ANCILLARY_PRESSURE_DT_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param p_crit Critical pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param p_crit_sd Standard deviation of p_crit in Pa; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: slope in Pa/K, std_dev in Pa/K, note.
 */
export function ancillary_pressure_dt_u(
  terms: number[][],
  t_crit: number,
  p_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  p_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["p_crit", p_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryPressureDt(t_crit, p_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Slope of the ancillary liquid density with a standard deviation of t: value, std_dev, note.
 * @customfunction ANCILLARY_LIQUID_DENSITY_DT_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param rho_crit_sd Standard deviation of rho_crit; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: slope in mol/(m^3 K), std_dev in mol/(m^3 K), note.
 */
export function ancillary_liquid_density_dt_u(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  rho_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["rho_crit", rho_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryLiquidDensityDt(t_crit, rho_crit, { value: t, stdDev }, terms.flat()),
  );
}

/**
 * Slope of the ancillary vapor density with a standard deviation of t: value, std_dev, note.
 * @customfunction ANCILLARY_VAPOR_DENSITY_DT_U
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @param terms_sd Standard deviations of terms; empty counts as 0; only 0 is accepted.
 * @param t_crit_sd Standard deviation of t_crit in K; empty counts as 0; only 0 is accepted.
 * @param rho_crit_sd Standard deviation of rho_crit; empty counts as 0; only 0 is accepted.
 * @param t_sd Standard deviation of t in K, a difference; empty counts as 0.
 * @returns Row: slope in mol/(m^3 K), std_dev in mol/(m^3 K), note.
 */
export function ancillary_vapor_density_dt_u(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
  terms_sd: number[][],
  t_crit_sd: number,
  rho_crit_sd: number,
  t_sd: number,
): (number | string)[][] {
  const d: Deviation[] = [
    ["terms", terms_sd],
    ["t_crit", t_crit_sd],
    ["rho_crit", rho_crit_sd],
    ["t", t_sd],
  ];
  return measured(d, (stdDev) =>
    engine().f64.ancillaryVaporDensityDt(t_crit, rho_crit, { value: t, stdDev }, terms.flat()),
  );
}
