// @generated regions: tools/gen_wasm_number_forms.py; edit plain declarations outside marked regions.
/** Flat record or term list, in the documented Wasm slot order. */
export type Slots = ReadonlyArray<number> | Float64Array | Float32Array;
export type Derivs = Readonly<{ a: number; a_d: number; a_t: number; a_dd: number; a_dt: number; a_tt: number }>;
export type State = Readonly<{ p: number; z: number; u: number; h: number; s: number; a: number; g: number; cv: number; cp: number; w: number; dp_drho: number; dp_dt: number; ln_phi: number }>;
export type Saturation = Readonly<{ p: number; rho_l: number; rho_v: number; iterations: number }>;
export type SaturationP = Readonly<{ t: number; rho_l: number; rho_v: number; iterations: number }>;
export type PtFlash = Readonly<{ phase: number; rho: number; state: State }>;
export type StateDerived = Readonly<{ kappa_t: number; alpha_p: number; mu_jt: number; kappa_s: number; gamma: number; kappa_isentropic: number }>;
export type Vaporization = Readonly<{ sat: Saturation; dh: number; ds: number; dp_dt: number }>;
export type SaturationSlopes = Readonly<{ vap: Vaporization; drho_l_dt: number; drho_v_dt: number; dh_l_dt: number; dh_v_dt: number; c_sat_l: number; c_sat_v: number }>;
export type QualityFlash = Readonly<{ t: number; p: number; rho_l: number; rho_v: number; rho: number; u: number; h: number; s: number }>;
/** quality is NaN for a single phase, matching the ABI. */
export type PxFlash = Readonly<{ t: number; rho: number; quality: number }>;
export type DensityFlash = Readonly<{ tag: 0; state: State }> | Readonly<{ tag: 1; quality: number; flash: QualityFlash }>;
export type CriticalPoint = Readonly<{ t: number; rho: number; p: number; iterations: number }>;
export type SpinodalDensities = Readonly<{ low: number; high: number }>;
export type Reducing = Readonly<{ t_r: number; rho_r: number; dt_dx: ReadonlyArray<number>; drho_dx: ReadonlyArray<number> }>;
export type MixtureAlpha = Readonly<{ ideal: Derivs; residual: Derivs; ideal_dx: ReadonlyArray<number>; residual_dx: ReadonlyArray<number> }>;
export type Departure = Derivs & Readonly<{ dx: ReadonlyArray<number> }>;
export declare const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export declare class HelmholtzError extends Error {
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input: string, reason: string);
}
/** A measured input: nominal value and standard deviation (0 or more). */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** A warning of a measured call; `near_limit` names the input. */
export type UncertainWarning = Readonly<{ kind: 'near_limit'; input: string }>;
/** Result of a measured call. `gradient` lists the slope for each measured input in argument order (here: t). */
export type UncertainResult = Readonly<{ value: number; stdDev: number; gradient: ReadonlyArray<number>;
  warnings: ReadonlyArray<UncertainWarning>; unavailable: Readonly<{ [output: string]: string }> }>;
/** Ice form number of the C library: 0 Ih, 1 III, 2 V, 3 VI, 4 VII. */
export type IceForm = 0 | 1 | 2 | 3 | 4;
/** Lowest and highest temperature (K) of a melting curve. */
export type MeltingRange = Readonly<{ lo: number; hi: number }>;
/** Both precisions accept f64 slots; f32 rounds within the module. */
export interface Functions {
  call(name: string, args: ArrayLike<number>): ReadonlyArray<number>;
  alpha0(ideal: Slots, delta: number, tau: number): Derivs;
  alphar(res: Slots, delta: number, tau: number): Derivs;
  powerTerms(delta: number, tau: number, terms: Slots): Derivs;
  gaussTerms(delta: number, tau: number, terms: Slots): Derivs;
  nonanalyticTerms(delta: number, tau: number, terms: Slots): Derivs;
  ancillaryPressure(t_crit: number, p_crit: number, t: number, terms: Slots): number;
  ancillaryPressure(t_crit: number, p_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  ancillaryLiquidDensity(t_crit: number, rho_crit: number, t: number, terms: Slots): number;
  ancillaryLiquidDensity(t_crit: number, rho_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  ancillaryVaporDensity(t_crit: number, rho_crit: number, t: number, terms: Slots): number;
  ancillaryVaporDensity(t_crit: number, rho_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  state(fluid: Slots, t: number, rho: number): State;
  densityPt(fluid: Slots, p: number, t: number, phase: number): number;
  flashPt(fluid: Slots, p: number, t: number): PtFlash;
  saturationT(fluid: Slots, t: number, rho_l0: number, vapor_start: number): Saturation;
  saturationP(fluid: Slots, p: number, t0: number, rho_l0: number, vapor_start: number): SaturationP;
  virialB(fluid: Slots, t: number): number;
  virialC(fluid: Slots, t: number): number;
  boyleTemperature(fluid: Slots, t_lo: number, t_hi: number): number;
  surfaceTension(t_crit: number, t: number, terms: Slots): number;
  surfaceTension(t_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  surfaceTensionDt(t_crit: number, t: number, terms: Slots): number;
  surfaceTensionDt(t_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  ancillaryPressureDt(t_crit: number, p_crit: number, t: number, terms: Slots): number;
  ancillaryPressureDt(t_crit: number, p_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  ancillaryLiquidDensityDt(t_crit: number, rho_crit: number, t: number, terms: Slots): number;
  ancillaryLiquidDensityDt(t_crit: number, rho_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  ancillaryVaporDensityDt(t_crit: number, rho_crit: number, t: number, terms: Slots): number;
  ancillaryVaporDensityDt(t_crit: number, rho_crit: number, t: number | Measured, terms: Slots): UncertainResult;
  sinhCoshTerms(tau: number, sinh: Slots, cosh: Slots): Derivs;
  doubleExpTerms(delta: number, tau: number, terms: Slots): Derivs;
  spinodalDensities(fluid: Slots, t: number): SpinodalDensities;
  ancillaryTemperature(t_crit: number, p_crit: number, t_min: number, p: number, terms: Slots): number;
  saturationPFromAncillary(fluid: Slots, t_min: number, p: number, pressure: Slots, liquid: Slots, vapor: Slots): SaturationP;
  stateDerived(fluid: Slots, t: number, rho: number): StateDerived;
  vaporization(fluid: Slots, t: number, rho_l0: number, rho_v0: number): Vaporization;
  saturationSlopes(fluid: Slots, t: number, liquid0: number, vapor0: number): SaturationSlopes;
  flashPh(fluid: Slots, p: number, h: number, t_lo: number, t_hi: number): PxFlash;
  flashPs(fluid: Slots, p: number, s: number, t_lo: number, t_hi: number): PxFlash;
  flashTq(fluid: Slots, t: number, quality: number, rho_l0: number, vapor_start: number): QualityFlash;
  flashPq(fluid: Slots, p: number, quality: number, t0: number, rho_l0: number, vapor_start: number): QualityFlash;
  flashTrho(fluid: Slots, t: number, rho: number, rho_l0: number, vapor_start: number): DensityFlash;
  virialBDt(fluid: Slots, t: number): number;
  jouleThomsonZeroDensity(fluid: Slots, t: number): number;
  jouleThomsonInversionZeroDensity(fluid: Slots, t_lo: number, t_hi: number): number;
  criticalPoint(fluid: Slots, t0: number, rho0: number): CriticalPoint;
  saturationTFromAncillary(fluid: Slots, t: number, liquid: Slots, vapor: Slots): Saturation;
  saturationTFromSpinodal(fluid: Slots, t: number): Saturation;
  reducingGerg(x: Slots, pure: Slots, pairs: Slots): Reducing;
  reducingLj(x: Slots, pure: Slots, pairs: Slots): Reducing;
  mixtureAlpha(x: Slots, components: ReadonlyArray<Slots>, t_r: number, rho_r: number, delta: number, tau: number): MixtureAlpha;
  departure(x: Slots, pairs: ReadonlyArray<Slots>, delta: number, tau: number): Departure;
  mixtureAlphaDeparture(x: Slots, components: ReadonlyArray<Slots>, t_r: number, rho_r: number, pairs: ReadonlyArray<Slots>, delta: number, tau: number): MixtureAlpha;
  waterViscosity(t: number, rho: number): number;
  waterViscosity(t: number | Measured, rho: number): UncertainResult;
  waterViscosityEnhanced(t: number, rho: number, drho_dp: number, drho_dp_ref: number): number;
  waterViscosityEnhanced(t: number | Measured, rho: number, drho_dp: number, drho_dp_ref: number): UncertainResult;
  waterConductivity(t: number, rho: number): number;
  waterConductivity(t: number | Measured, rho: number): UncertainResult;
  waterConductivityEnhanced(t: number, rho: number, cp: number, cv: number, viscosity: number, drho_dp: number, drho_dp_ref: number): number;
  waterConductivityEnhanced(t: number | Measured, rho: number, cp: number, cv: number, viscosity: number, drho_dp: number, drho_dp_ref: number): UncertainResult;
  meltingPressure(ice: IceForm, t: number): number;
  meltingPressure(ice: IceForm, t: number | Measured): UncertainResult;
  meltingRange(ice: IceForm): MeltingRange;
  sublimationPressure(t: number): number;
  sublimationPressure(t: number | Measured): UncertainResult;
}
export type Loaded = Readonly<{ version: string; exports: WebAssembly.Exports; functionNames: ReadonlyArray<string>; f64: Readonly<Functions>; f32: Readonly<Functions> }>;
/** With no argument, load the helmholtz.wasm file packaged next to helmholtz.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Loaded>;
