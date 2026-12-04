import { call, engine } from "./engine.ts";

/**
 * Vapor pressure from a caller-supplied ancillary fit.
 * @customfunction ANCILLARY_PRESSURE
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param p_crit Critical pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Vapor pressure in Pa.
 */
export function ancillary_pressure(
  terms: number[][],
  t_crit: number,
  p_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryPressure(t_crit, p_crit, t, terms.flat()));
}

/**
 * Saturated liquid density from a caller-supplied ancillary fit.
 * @customfunction ANCILLARY_LIQUID_DENSITY
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Liquid molar density in mol/m^3.
 */
export function ancillary_liquid_density(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryLiquidDensity(t_crit, rho_crit, t, terms.flat()));
}

/**
 * Saturated vapor density from a caller-supplied ancillary fit.
 * @customfunction ANCILLARY_VAPOR_DENSITY
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Vapor molar density in mol/m^3.
 */
export function ancillary_vapor_density(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryVaporDensity(t_crit, rho_crit, t, terms.flat()));
}

/**
 * Surface tension from a caller-supplied sum of powers.
 * @customfunction SURFACE_TENSION
 * @param terms n in N/m, dimensionless exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Surface tension in N/m.
 */
export function surface_tension(terms: number[][], t_crit: number, t: number): number {
  return call(() => engine().f64.surfaceTension(t_crit, t, terms.flat()));
}
