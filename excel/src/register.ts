import { load } from "../../wasm/js/helmholtz.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const associations = {
  ANCILLARY_PRESSURE: functions.ancillary_pressure,
  ANCILLARY_LIQUID_DENSITY: functions.ancillary_liquid_density,
  ANCILLARY_VAPOR_DENSITY: functions.ancillary_vapor_density,
  SURFACE_TENSION: functions.surface_tension,
  SURFACE_TENSION_DT: functions.surface_tension_dt,
  ANCILLARY_PRESSURE_DT: functions.ancillary_pressure_dt,
  ANCILLARY_LIQUID_DENSITY_DT: functions.ancillary_liquid_density_dt,
  ANCILLARY_VAPOR_DENSITY_DT: functions.ancillary_vapor_density_dt,
  ANCILLARY_PRESSURE_U: functions.ancillary_pressure_u,
  ANCILLARY_LIQUID_DENSITY_U: functions.ancillary_liquid_density_u,
  ANCILLARY_VAPOR_DENSITY_U: functions.ancillary_vapor_density_u,
  SURFACE_TENSION_U: functions.surface_tension_u,
  SURFACE_TENSION_DT_U: functions.surface_tension_dt_u,
  ANCILLARY_PRESSURE_DT_U: functions.ancillary_pressure_dt_u,
  ANCILLARY_LIQUID_DENSITY_DT_U: functions.ancillary_liquid_density_dt_u,
  ANCILLARY_VAPOR_DENSITY_DT_U: functions.ancillary_vapor_density_dt_u,
  ALPHA0: functions.alpha0,
  SINH_COSH_TERMS: functions.sinh_cosh_terms,
  POWER_TERMS: functions.power_terms,
  GAUSS_TERMS: functions.gauss_terms,
  NONANALYTIC_TERMS: functions.nonanalytic_terms,
  ALPHAR: functions.alphar,
  DOUBLE_EXP_TERMS: functions.double_exp_terms,
  DENSITY_PT: functions.density_pt,
  SPINODAL_DENSITIES: functions.spinodal_densities,
  SATURATION_P: functions.saturation_p,
  ANCILLARY_TEMPERATURE: functions.ancillary_temperature,
  SATURATION_P_FROM_ANCILLARY: functions.saturation_p_from_ancillary,
  STATE_DERIVED: functions.state_derived,
  MELTING_PRESSURE: functions.melting_pressure,
  MELTING_RANGE: functions.melting_range,
  SUBLIMATION_PRESSURE: functions.sublimation_pressure,
  WATER_VISCOSITY: functions.water_viscosity,
  WATER_VISCOSITY_ENHANCED: functions.water_viscosity_enhanced,
  WATER_CONDUCTIVITY: functions.water_conductivity,
  WATER_CONDUCTIVITY_ENHANCED: functions.water_conductivity_enhanced,
  STATE: functions.state,
  VAPORIZATION: functions.vaporization,
  SATURATION_SLOPES: functions.saturation_slopes,
  SATURATION_T: functions.saturation_t,
  CRITICAL_POINT: functions.critical_point,
  SATURATION_T_FROM_ANCILLARY: functions.saturation_t_from_ancillary,
  SATURATION_T_FROM_SPINODAL: functions.saturation_t_from_spinodal,
  FLASH_PT: functions.flash_pt,
  FLASH_PH: functions.flash_ph,
  FLASH_PS: functions.flash_ps,
  FLASH_TQ: functions.flash_tq,
  FLASH_PQ: functions.flash_pq,
  FLASH_TRHO: functions.flash_trho,
  VIRIAL_B: functions.virial_b,
  VIRIAL_C: functions.virial_c,
  BOYLE_TEMPERATURE: functions.boyle_temperature,
  VIRIAL_B_DT: functions.virial_b_dt,
  JOULE_THOMSON_ZERO_DENSITY: functions.joule_thomson_zero_density,
  JOULE_THOMSON_INVERSION_ZERO_DENSITY: functions.joule_thomson_inversion_zero_density,
  REDUCING_GERG: functions.reducing_gerg,
  REDUCING_LJ: functions.reducing_lj,
  MIXTURE_ALPHA: functions.mixture_alpha,
  DEPARTURE: functions.departure,
  MIXTURE_ALPHA_DEPARTURE: functions.mixture_alpha_departure,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./helmholtz.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Helmholtz module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
