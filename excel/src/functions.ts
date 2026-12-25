import type { Derivs, IceForm, SaturationP, Vaporization } from "../../wasm/js/helmholtz.js";
import { call, engine } from "./engine.ts";

export * from "./uncertain.ts";

/** Density branch numbers: liquid 0, vapor 1, stable 2. */
export const PHASE = Object.freeze({ liquid: 0, vapor: 1, stable: 2 } as const);

function phaseCode(phase: number): number {
  const codes: readonly number[] = [PHASE.liquid, PHASE.vapor, PHASE.stable];
  if (!Number.isFinite(phase) || !Number.isInteger(phase) || !codes.includes(phase)) {
    throw Object.assign(new Error("phase must be finite and whole: 0 liquid, 1 vapor, 2 stable"), {
      name: "#VALUE!",
    });
  }
  return phase;
}

/** Ice form numbers: Ih 0, III 1, V 2, VI 3, VII 4. */
export const ICE = Object.freeze({ Ih: 0, III: 1, V: 2, VI: 3, VII: 4 } as const);

function iceCode(ice: number): IceForm {
  if (!Number.isInteger(ice) || ice < 0 || ice > 4) {
    throw Object.assign(new Error("ice must be a whole number: 0 Ih, 1 III, 2 V, 3 VI, 4 VII"), {
      name: "#VALUE!",
    });
  }
  return ice as IceForm;
}

function derivs(load: () => Derivs): number[][] {
  const value = call(load);
  return [[value.a, value.a_d, value.a_t, value.a_dd, value.a_dt, value.a_tt]];
}

function saturation(load: () => SaturationP): number[][] {
  const value = call(load);
  return [[value.t, value.rho_l, value.rho_v, value.iterations]];
}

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

/**
 * Temperature slope of surface tension.
 * @customfunction SURFACE_TENSION_DT
 * @param terms n in N/m and exponent t, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Slope in N/(m K).
 */
export function surface_tension_dt(terms: number[][], t_crit: number, t: number): number {
  return call(() => engine().f64.surfaceTensionDt(t_crit, t, terms.flat()));
}

/**
 * Temperature slope of the ancillary pressure.
 * @customfunction ANCILLARY_PRESSURE_DT
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param p_crit Critical pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Slope in Pa/K.
 */
export function ancillary_pressure_dt(
  terms: number[][],
  t_crit: number,
  p_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryPressureDt(t_crit, p_crit, t, terms.flat()));
}

/**
 * Temperature slope of ancillary liquid density.
 * @customfunction ANCILLARY_LIQUID_DENSITY_DT
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Slope in mol/(m^3 K).
 */
export function ancillary_liquid_density_dt(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryLiquidDensityDt(t_crit, rho_crit, t, terms.flat()));
}

/**
 * Temperature slope of ancillary vapor density.
 * @customfunction ANCILLARY_VAPOR_DENSITY_DT
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param rho_crit Critical molar density in mol/m^3, finite and > 0.
 * @param t Temperature in K, finite and 0 < t <= t_crit.
 * @returns Slope in mol/(m^3 K).
 */
export function ancillary_vapor_density_dt(
  terms: number[][],
  t_crit: number,
  rho_crit: number,
  t: number,
): number {
  return call(() => engine().f64.ancillaryVaporDensityDt(t_crit, rho_crit, t, terms.flat()));
}

/**
 * Ideal-gas Helmholtz energy and its plain partial derivatives.
 * @customfunction ALPHA0
 * @param ideal Slots a1, a2, c, counts, then power n, t and Planck v, theta; finite, theta > 0.
 * @param delta Reduced density rho/rho_red, finite and > 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function alpha0(ideal: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.alpha0(ideal.flat(), delta, tau));
}

/**
 * Generalized ideal sinh and cosh terms and their plain partial derivatives.
 * @customfunction SINH_COSH_TERMS
 * @param sinh Rows v, theta; v finite, theta finite and > 0.
 * @param cosh Rows v, theta; v finite, theta finite and > 0.
 * @param tau Dimensionless tau, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function sinh_cosh_terms(sinh: number[][], cosh: number[][], tau: number): number[][] {
  return derivs(() => engine().f64.sinhCoshTerms(tau, sinh.flat(), cosh.flat()));
}

/**
 * Sum of polynomial and exponential residual terms.
 * @customfunction POWER_TERMS
 * @param terms Rows n, d, t, l, gamma; n and t finite, integer d in 1..=64, integer l in 0..=64, gamma > 0 if l > 0.
 * @param delta Reduced density rho/rho_red, finite and >= 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function power_terms(terms: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.powerTerms(delta, tau, terms.flat()));
}

/**
 * Sum of Gaussian bell-shaped residual terms.
 * @customfunction GAUSS_TERMS
 * @param terms Rows n, d, t, eta, beta, gamma, epsilon; finite, integer d in 1..=64, eta and beta >= 0.
 * @param delta Reduced density rho/rho_red, finite and >= 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function gauss_terms(terms: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.gaussTerms(delta, tau, terms.flat()));
}

/**
 * Sum of non-analytic residual terms.
 * @customfunction NONANALYTIC_TERMS
 * @param terms Rows n, a, b, beta, A, B, C, D; a >= 1, b > 0, 0 < beta <= 1/2, A, B, C, D > 0.
 * @param delta Reduced density rho/rho_red, finite and >= 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function nonanalytic_terms(terms: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.nonanalyticTerms(delta, tau, terms.flat()));
}

/**
 * Residual Helmholtz energy and its plain partial derivatives.
 * @customfunction ALPHAR
 * @param res Power, gauss, and nonanalytic counts, then those term rows.
 * @param delta Reduced density rho/rho_red, finite and >= 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function alphar(res: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.alphar(res.flat(), delta, tau));
}

/**
 * Sum of double-exponential residual terms.
 * @customfunction DOUBLE_EXP_TERMS
 * @param terms Rows n, d, t, ld, gd, lt, gt; n, t finite; integer d, ld in 1..=64, integer lt > 0, gd and gt finite and > 0.
 * @param delta Reduced density rho/rho_red, finite and >= 0.
 * @param tau Inverse reduced temperature t_red/T, finite and > 0.
 * @returns One row a, a_d, a_t, a_dd, a_dt, a_tt, dimensionless.
 */
export function double_exp_terms(terms: number[][], delta: number, tau: number): number[][] {
  return derivs(() => engine().f64.doubleExpTerms(delta, tau, terms.flat()));
}

/**
 * Molar density at pressure and temperature for one phase branch.
 * @customfunction DENSITY_PT
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and > 0.
 * @param phase Finite integer: 0 liquid, 1 vapor, or 2 stable (PHASE table).
 * @returns Molar density in mol/m^3.
 */
export function density_pt(fluid: number[][], p: number, t: number, phase: number): number {
  const code = phaseCode(phase);
  return call(() => engine().f64.densityPt(fluid.flat(), p, t, code));
}

/**
 * Least and greatest spinodal densities at one temperature.
 * @customfunction SPINODAL_DENSITIES
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @returns One row low, high: spinodal molar densities in mol/m^3.
 */
export function spinodal_densities(fluid: number[][], t: number): number[][] {
  return call(() => {
    const value = engine().f64.spinodalDensities(fluid.flat(), t);
    return [[value.low, value.high]];
  });
}

/**
 * Saturation temperature and densities at a pressure.
 * @customfunction SATURATION_P
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite, > 0, and below p_crit.
 * @param t0 Start temperature in K, finite, > 0, and below t_crit.
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor_start Start vapor density in mol/m^3, finite, > 0, and below rho_l0.
 * @returns One row t (K), rho_l, rho_v (mol/m^3), iterations (1 to 100).
 */
export function saturation_p(
  fluid: number[][],
  p: number,
  t0: number,
  rho_l0: number,
  vapor_start: number,
): number[][] {
  return saturation(() => engine().f64.saturationP(fluid.flat(), p, t0, rho_l0, vapor_start));
}

/**
 * Temperature that an increasing ancillary pressure fit assigns to a pressure.
 * @customfunction ANCILLARY_TEMPERATURE
 * @param terms Dimensionless n, exponent t pairs, row by row; n finite, t finite and > 0.
 * @param t_crit Critical temperature in K, finite and > 0.
 * @param p_crit Critical pressure in Pa, finite and > 0.
 * @param t_min Lower temperature in K, finite and 0 < t_min < t_crit.
 * @param p Pressure in Pa, finite and 0 < p < p_crit.
 * @returns Temperature in K.
 */
export function ancillary_temperature(
  terms: number[][],
  t_crit: number,
  p_crit: number,
  t_min: number,
  p: number,
): number {
  return call(() => engine().f64.ancillaryTemperature(t_crit, p_crit, t_min, p, terms.flat()));
}

/**
 * Saturation at pressure, started from three ancillary fits.
 * @customfunction SATURATION_P_FROM_ANCILLARY
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param pressure Ancillary pressure rows n, t; n finite, t finite and > 0.
 * @param liquid Ancillary liquid-density rows n, t; n finite, t finite and > 0.
 * @param vapor Ancillary vapor-density rows n, t; n finite, t finite and > 0.
 * @param t_min Lower temperature in K, finite and 0 < t_min < t_crit.
 * @param p Pressure in Pa, finite, > 0, and below p_crit.
 * @returns One row t (K), rho_l, rho_v (mol/m^3), iterations (1 to 100).
 */
export function saturation_p_from_ancillary(
  fluid: number[][],
  pressure: number[][],
  liquid: number[][],
  vapor: number[][],
  t_min: number,
  p: number,
): number[][] {
  return saturation(() =>
    engine().f64.saturationPFromAncillary(
      fluid.flat(),
      t_min,
      p,
      pressure.flat(),
      liquid.flat(),
      vapor.flat(),
    ),
  );
}

/**
 * Derived response properties of a mechanically stable state.
 * @customfunction STATE_DERIVED
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @param rho Molar density in mol/m^3, finite and > 0.
 * @returns One row kappa_t (1/Pa), alpha_p (1/K), mu_jt (K/Pa), kappa_s (1/Pa), gamma, kappa_isentropic.
 */
export function state_derived(fluid: number[][], t: number, rho: number): number[][] {
  return call(() => {
    const value = engine().f64.stateDerived(fluid.flat(), t, rho);
    return [
      [
        value.kappa_t,
        value.alpha_p,
        value.mu_jt,
        value.kappa_s,
        value.gamma,
        value.kappa_isentropic,
      ],
    ];
  });
}

function row(load: () => Readonly<Record<string, number>>): number[][] {
  return [Object.values(call(load))];
}

function vaporRow(value: Vaporization): number[] {
  return [...Object.values(value.sat), value.dh, value.ds, value.dp_dt];
}
/** Thermodynamic state at temperature and molar density.
 * @customfunction STATE
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @param rho Molar density in mol/m^3, finite and > 0.
 * @returns One row p (Pa), z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi; energies J/mol, s and capacities J/(mol K), w m/s, derivatives Pa m^3/mol and Pa/K.
 */
export function state(fluid: number[][], t: number, rho: number): number[][] {
  return row(() => engine().f64.state(fluid.flat(), t, rho));
}
/** Latent heat, entropy change and saturation pressure slope.
 * @customfunction VAPORIZATION
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param rho_v0 Start vapor density in mol/m^3, finite and 0 < rho_v0 < rho_l0.
 * @returns One row p (Pa), rho_l, rho_v (mol/m^3), iterations, dh (J/mol), ds (J/(mol K)), dp_dt (Pa/K).
 */
export function vaporization(
  fluid: number[][],
  t: number,
  rho_l0: number,
  rho_v0: number,
): number[][] {
  return call(() => {
    const value = engine().f64.vaporization(fluid.flat(), t, rho_l0, rho_v0);
    return [vaporRow(value)];
  });
}
/** Slopes of saturated properties along the saturation line.
 * @customfunction SATURATION_SLOPES
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @param liquid0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor0 Start vapor density in mol/m^3, finite and 0 < vapor0 < liquid0.
 * @returns One row p (Pa), rho_l, rho_v (mol/m^3), iterations, dh (J/mol), ds (J/(mol K)), dp_dt (Pa/K), drho_l_dt, drho_v_dt (mol/(m^3 K)), dh_l_dt, dh_v_dt, c_sat_l, c_sat_v (J/(mol K)).
 */
export function saturation_slopes(
  fluid: number[][],
  t: number,
  liquid0: number,
  vapor0: number,
): number[][] {
  return call(() => {
    const value = engine().f64.saturationSlopes(fluid.flat(), t, liquid0, vapor0);
    return [
      [
        ...vaporRow(value.vap),
        value.drho_l_dt,
        value.drho_v_dt,
        value.dh_l_dt,
        value.dh_v_dt,
        value.c_sat_l,
        value.c_sat_v,
      ],
    ];
  });
}
/** Saturation pressure and densities at a temperature.
 * @customfunction SATURATION_T
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor_start Start vapor density in mol/m^3, finite and 0 < vapor_start < rho_l0.
 * @returns One row p (Pa), rho_l, rho_v (mol/m^3), iterations (1 to 100).
 */
export function saturation_t(
  fluid: number[][],
  t: number,
  rho_l0: number,
  vapor_start: number,
): number[][] {
  return row(() => engine().f64.saturationT(fluid.flat(), t, rho_l0, vapor_start));
}
/**
 * Critical point of a fluid model, found by Newton iteration from a start.
 * @customfunction CRITICAL_POINT
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t0 Start temperature in K, finite and > 0.
 * @param rho0 Start molar density in mol/m^3, finite and > 0.
 * @returns One row t (K), rho (mol/m^3), p (Pa), iterations.
 */
export function critical_point(fluid: number[][], t0: number, rho0: number): number[][] {
  return row(() => engine().f64.criticalPoint(fluid.flat(), t0, rho0));
}
/**
 * Saturation at temperature, started from ancillary density fits.
 * @customfunction SATURATION_T_FROM_ANCILLARY
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @param liquid Ancillary liquid-density rows n, t; n finite, t finite and > 0.
 * @param vapor Ancillary vapor-density rows n, t; n finite, t finite and > 0.
 * @returns One row p (Pa), rho_l, rho_v (mol/m^3), iterations.
 */
export function saturation_t_from_ancillary(
  fluid: number[][],
  t: number,
  liquid: number[][],
  vapor: number[][],
): number[][] {
  return row(() =>
    engine().f64.saturationTFromAncillary(fluid.flat(), t, liquid.flat(), vapor.flat()),
  );
}
/**
 * Saturation at temperature, started from the spinodal densities.
 * @customfunction SATURATION_T_FROM_SPINODAL
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @returns One row p (Pa), rho_l, rho_v (mol/m^3), iterations.
 */
export function saturation_t_from_spinodal(fluid: number[][], t: number): number[][] {
  return row(() => engine().f64.saturationTFromSpinodal(fluid.flat(), t));
}
/** Stable phase and state at pressure and temperature.
 * @customfunction FLASH_PT
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite and > 0.
 * @param t Temperature in K, finite and > 0.
 * @returns One row phase (0 liquid, 1 vapor, 2 supercritical), rho (mol/m^3), then p (Pa), z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi; energies J/mol, s and capacities J/(mol K), w m/s, derivatives Pa m^3/mol and Pa/K.
 */
export function flash_pt(fluid: number[][], p: number, t: number): number[][] {
  return call(() => {
    const value = engine().f64.flashPt(fluid.flat(), p, t);
    return [[value.phase, value.rho, ...Object.values(value.state)]];
  });
}
/** Temperature and density at pressure and molar enthalpy.
 * @customfunction FLASH_PH
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite and > 0.
 * @param h Molar enthalpy in J/mol, finite.
 * @param t_lo Lower bracket in K, finite and > 0.
 * @param t_hi Upper bracket in K, finite and > t_lo; must bracket the target.
 * @returns One row t (K), rho (mol/m^3), quality (mole fraction, NaN for single phase).
 */
export function flash_ph(
  fluid: number[][],
  p: number,
  h: number,
  t_lo: number,
  t_hi: number,
): number[][] {
  return row(() => engine().f64.flashPh(fluid.flat(), p, h, t_lo, t_hi));
}
/** Temperature and density at pressure and molar entropy.
 * @customfunction FLASH_PS
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite and > 0.
 * @param s Molar entropy in J/(mol K), finite.
 * @param t_lo Lower bracket in K, finite and > 0.
 * @param t_hi Upper bracket in K, finite and > t_lo; must bracket the target.
 * @returns One row t (K), rho (mol/m^3), quality (mole fraction, NaN for single phase).
 */
export function flash_ps(
  fluid: number[][],
  p: number,
  s: number,
  t_lo: number,
  t_hi: number,
): number[][] {
  return row(() => engine().f64.flashPs(fluid.flat(), p, s, t_lo, t_hi));
}
/** Two-phase state at temperature and vapor mole fraction.
 * @customfunction FLASH_TQ
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and 0 < t < t_crit.
 * @param quality Vapor mole fraction, finite and in [0, 1].
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor_start Start vapor density in mol/m^3, finite and 0 < vapor_start < rho_l0.
 * @returns One row t (K), p (Pa), rho_l, rho_v, rho (mol/m^3), u, h (J/mol), s (J/(mol K)).
 */
export function flash_tq(
  fluid: number[][],
  t: number,
  quality: number,
  rho_l0: number,
  vapor_start: number,
): number[][] {
  return row(() => engine().f64.flashTq(fluid.flat(), t, quality, rho_l0, vapor_start));
}
/** Two-phase state at pressure and vapor mole fraction.
 * @customfunction FLASH_PQ
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param p Pressure in Pa, finite and 0 < p < p_crit.
 * @param quality Vapor mole fraction, finite and in [0, 1].
 * @param t0 Start temperature in K, finite and 0 < t0 < t_crit.
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor_start Start vapor density in mol/m^3, finite and 0 < vapor_start < rho_l0.
 * @returns One row t (K), p (Pa), rho_l, rho_v, rho (mol/m^3), u, h (J/mol), s (J/(mol K)).
 */
export function flash_pq(
  fluid: number[][],
  p: number,
  quality: number,
  t0: number,
  rho_l0: number,
  vapor_start: number,
): number[][] {
  return row(() => engine().f64.flashPq(fluid.flat(), p, quality, t0, rho_l0, vapor_start));
}
/** Single-phase state or vapor-liquid split at a bulk density.
 * @customfunction FLASH_TRHO
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @param rho Molar density in mol/m^3, finite and > 0.
 * @param rho_l0 Start liquid density in mol/m^3, finite and > 0.
 * @param vapor_start Start vapor density in mol/m^3, finite and 0 < vapor_start < rho_l0.
 * @returns One row: tag 0 then p (Pa), z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi; energies J/mol, s and capacities J/(mol K), w m/s, derivatives Pa m^3/mol and Pa/K. Tag 1 then quality, t (K), p (Pa), rho_l, rho_v, rho (mol/m^3), u, h (J/mol), s (J/(mol K)).
 */
export function flash_trho(
  fluid: number[][],
  t: number,
  rho: number,
  rho_l0: number,
  vapor_start: number,
): number[][] {
  return call(() => {
    const value = engine().f64.flashTrho(fluid.flat(), t, rho, rho_l0, vapor_start);
    return [
      value.tag === 0
        ? [value.tag, ...Object.values(value.state)]
        : [value.tag, value.quality, ...Object.values(value.flash)],
    ];
  });
}
/** Second molar virial coefficient.
 * @customfunction VIRIAL_B
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @returns Second virial coefficient in m^3/mol.
 */
export function virial_b(fluid: number[][], t: number): number {
  return call(() => engine().f64.virialB(fluid.flat(), t));
}
/** Third molar virial coefficient.
 * @customfunction VIRIAL_C
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @returns Third virial coefficient in m^6/mol^2.
 */
export function virial_c(fluid: number[][], t: number): number {
  return call(() => engine().f64.virialC(fluid.flat(), t));
}
/** Temperature where the second virial coefficient is zero.
 * @customfunction BOYLE_TEMPERATURE
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t_lo Lower bracket in K, finite and > 0.
 * @param t_hi Upper bracket in K, finite and > t_lo; must bracket the target.
 * @returns Boyle temperature in K.
 */
export function boyle_temperature(fluid: number[][], t_lo: number, t_hi: number): number {
  return call(() => engine().f64.boyleTemperature(fluid.flat(), t_lo, t_hi));
}
/** Temperature derivative of the second virial coefficient.
 * @customfunction VIRIAL_B_DT
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @returns Derivative in m^3/(mol K).
 */
export function virial_b_dt(fluid: number[][], t: number): number {
  return call(() => engine().f64.virialBDt(fluid.flat(), t));
}
/** Joule-Thomson coefficient in the zero-density limit.
 * @customfunction JOULE_THOMSON_ZERO_DENSITY
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t Temperature in K, finite and > 0.
 * @returns Joule-Thomson coefficient in K/Pa.
 */
export function joule_thomson_zero_density(fluid: number[][], t: number): number {
  return call(() => engine().f64.jouleThomsonZeroDensity(fluid.flat(), t));
}
/** Temperature of zero-density Joule-Thomson inversion.
 * @customfunction JOULE_THOMSON_INVERSION_ZERO_DENSITY
 * @param fluid Slots; finite constants > 0, rho_max > rho_crit. K, mol/m^3, J/(mol K), kg/mol, Pa.
 * @param t_lo Lower bracket in K, finite and > 0.
 * @param t_hi Upper bracket in K, finite and > t_lo; must bracket the target.
 * @returns Inversion temperature in K.
 */
export function joule_thomson_inversion_zero_density(
  fluid: number[][],
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.jouleThomsonInversionZeroDensity(fluid.flat(), t_lo, t_hi));
}
/** GERG-2008 reducing functions and composition derivatives.
 * @customfunction REDUCING_GERG
 * @param x Mole fractions, 1 to 8 entries summing to 1.
 * @param pure Critical t_c (K) and rho_c (mol/m^3), one row per component.
 * @param pairs Binary beta_T, gamma_T, beta_v, gamma_v, one row per pair.
 * @returns One row: t_r (K), rho_r (mol/m^3), dt_dx (K), drho_dx (mol/m^3).
 */
export function reducing_gerg(x: number[][], pure: number[][], pairs: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.reducingGerg(x.flat(), pure.flat(), pairs.flat());
    return [[r.t_r, r.rho_r, ...r.dt_dx, ...r.drho_dx]];
  });
}
/** Lemmon-Jacobsen reducing functions and composition derivatives.
 * @customfunction REDUCING_LJ
 * @param x Mole fractions, 1 to 8 entries summing to 1.
 * @param pure Critical t_c (K) and rho_c (mol/m^3), one row per component.
 * @param pairs Binary zeta_T (K), zeta_v (m^3/mol), one row per pair.
 * @returns One row: t_r (K), rho_r (mol/m^3), dt_dx (K), drho_dx (mol/m^3).
 */
export function reducing_lj(x: number[][], pure: number[][], pairs: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.reducingLj(x.flat(), pure.flat(), pairs.flat());
    return [[r.t_r, r.rho_r, ...r.dt_dx, ...r.drho_dx]];
  });
}
/** Mixture Helmholtz energy without departure and composition derivatives.
 * @customfunction MIXTURE_ALPHA
 * @param x Mole fractions, 1 to 8 entries summing to 1.
 * @param components Counted component slot stream: count, then each component's critical, ideal and residual slots.
 * @param t_r Reducing temperature in K, finite and > 0.
 * @param rho_r Reducing molar density in mol/m^3, finite and > 0.
 * @param delta Reduced density, finite and > 0.
 * @param tau Reciprocal reduced temperature, finite and > 0.
 * @returns One row: ideal derivs (6), residual derivs (6), ideal_dx (n), residual_dx (n).
 */
export function mixture_alpha(
  x: number[][],
  components: number[][],
  t_r: number,
  rho_r: number,
  delta: number,
  tau: number,
): number[][] {
  return call(() => {
    const xf = x.flat();
    const out = engine().f64.call("mixture_alpha", [
      xf.length,
      ...xf,
      ...components.flat(),
      t_r,
      rho_r,
      delta,
      tau,
    ]);
    return [[...out]];
  });
}
/** Mixture departure function and composition derivatives.
 * @customfunction DEPARTURE
 * @param x Mole fractions, 1 to 8 entries summing to 1.
 * @param pairs Counted departure-pair slot stream: count, then each pair's f, counts, power terms and GERG terms.
 * @param delta Reduced density, finite and > 0.
 * @param tau Reciprocal reduced temperature, finite and > 0.
 * @returns One row: a, a_d, a_t, a_dd, a_dt, a_tt, dx (n).
 */
export function departure(
  x: number[][],
  pairs: number[][],
  delta: number,
  tau: number,
): number[][] {
  return call(() => {
    const xf = x.flat();
    const out = engine().f64.call("departure", [xf.length, ...xf, ...pairs.flat(), delta, tau]);
    return [[...out]];
  });
}
/** Mixture Helmholtz energy with departure and composition derivatives.
 * @customfunction MIXTURE_ALPHA_DEPARTURE
 * @param x Mole fractions, 1 to 8 entries summing to 1.
 * @param components Counted component slot stream: count, then each component's critical, ideal and residual slots.
 * @param t_r Reducing temperature in K, finite and > 0.
 * @param rho_r Reducing molar density in mol/m^3, finite and > 0.
 * @param pairs Counted departure-pair slot stream: count, then each pair's f, counts, power terms and GERG terms.
 * @param delta Reduced density, finite and > 0.
 * @param tau Reciprocal reduced temperature, finite and > 0.
 * @returns One row: ideal derivs (6), residual derivs (6), ideal_dx (n), residual_dx (n).
 */
export function mixture_alpha_departure(
  x: number[][],
  components: number[][],
  t_r: number,
  rho_r: number,
  pairs: number[][],
  delta: number,
  tau: number,
): number[][] {
  return call(() => {
    const xf = x.flat();
    const out = engine().f64.call("mixture_alpha_departure", [
      xf.length,
      ...xf,
      ...components.flat(),
      t_r,
      rho_r,
      ...pairs.flat(),
      delta,
      tau,
    ]);
    return [[...out]];
  });
}

/**
 * Melting pressure of water ice (IAPWS R14-08).
 * @customfunction MELTING_PRESSURE
 * @param ice Ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII.
 * @param t Temperature in K, inside the range of the ice form (see MELTING_RANGE).
 * @returns Melting pressure in Pa.
 */
export function melting_pressure(ice: number, t: number): number {
  const form = iceCode(ice);
  return call(() => engine().f64.meltingPressure(form, t));
}

/**
 * Temperature range of the melting curve of an ice form.
 * @customfunction MELTING_RANGE
 * @param ice Ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII.
 * @returns One row: lowest and highest temperature in K.
 */
export function melting_range(ice: number): number[][] {
  const form = iceCode(ice);
  return call(() => {
    const value = engine().f64.meltingRange(form);
    return [[value.lo, value.hi]];
  });
}

/**
 * Sublimation pressure of ice Ih (IAPWS R14-08).
 * @customfunction SUBLIMATION_PRESSURE
 * @param t Temperature in K, 50 <= t <= 273.16.
 * @returns Sublimation pressure in Pa.
 */
export function sublimation_pressure(t: number): number {
  return call(() => engine().f64.sublimationPressure(t));
}

/**
 * Dynamic viscosity of water without the critical enhancement (IAPWS R12-08).
 * @customfunction WATER_VISCOSITY
 * @param t Temperature in K, finite and > 0.
 * @param rho Mass density in kg/m^3, finite and >= 0.
 * @returns Viscosity in Pa s.
 */
export function water_viscosity(t: number, rho: number): number {
  return call(() => engine().f64.waterViscosity(t, rho));
}

/**
 * Dynamic viscosity of water with the critical enhancement (IAPWS R12-08).
 * @customfunction WATER_VISCOSITY_ENHANCED
 * @param t Temperature in K, finite and > 0.
 * @param rho Mass density in kg/m^3, finite and >= 0.
 * @param drho_dp Derivative of density with pressure at t, in kg/(m^3 Pa).
 * @param drho_dp_ref Same derivative at the reference temperature, in kg/(m^3 Pa).
 * @returns Viscosity in Pa s.
 */
export function water_viscosity_enhanced(
  t: number,
  rho: number,
  drho_dp: number,
  drho_dp_ref: number,
): number {
  return call(() => engine().f64.waterViscosityEnhanced(t, rho, drho_dp, drho_dp_ref));
}

/**
 * Thermal conductivity of water without the critical enhancement (IAPWS R15-11).
 * @customfunction WATER_CONDUCTIVITY
 * @param t Temperature in K, finite and > 0.
 * @param rho Mass density in kg/m^3, finite and >= 0.
 * @returns Thermal conductivity in W/(m K).
 */
export function water_conductivity(t: number, rho: number): number {
  return call(() => engine().f64.waterConductivity(t, rho));
}

/**
 * Thermal conductivity of water with the critical enhancement (IAPWS R15-11).
 * @customfunction WATER_CONDUCTIVITY_ENHANCED
 * @param t Temperature in K, finite and > 0.
 * @param rho Mass density in kg/m^3, finite and >= 0.
 * @param cp Isobaric heat capacity in J/(kg K).
 * @param cv Isochoric heat capacity in J/(kg K).
 * @param viscosity Viscosity in Pa s.
 * @param drho_dp Derivative of density with pressure at t, in kg/(m^3 Pa).
 * @param drho_dp_ref Same derivative at the reference temperature, in kg/(m^3 Pa).
 * @returns Thermal conductivity in W/(m K).
 */
export function water_conductivity_enhanced(
  t: number,
  rho: number,
  cp: number,
  cv: number,
  viscosity: number,
  drho_dp: number,
  drho_dp_ref: number,
): number {
  return call(() =>
    engine().f64.waterConductivityEnhanced(t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref),
  );
}
