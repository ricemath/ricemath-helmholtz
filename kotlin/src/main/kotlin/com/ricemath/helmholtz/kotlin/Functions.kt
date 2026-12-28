// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Functions")

package com.ricemath.helmholtz.kotlin

import com.ricemath.helmholtz.Helmholtz as JavaHelmholtz

/**
 * alpha0.
 *
 * C function: `rm_helmholtz_alpha0`.
 *
 * @param ideal ideal input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun alpha0(ideal: Ideal, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.alpha0(ideal, delta, tau)

/**
 * alpha0.
 *
 * C function: `rm_helmholtz_alpha0_f32`.
 *
 * @param ideal ideal input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun alpha0(ideal: IdealF32, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.alpha0(ideal, delta, tau)

/**
 * alphar.
 *
 * C function: `rm_helmholtz_alphar`.
 *
 * @param residual residual input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun alphar(residual: Residual, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.alphar(residual, delta, tau)

/**
 * alphar.
 *
 * C function: `rm_helmholtz_alphar_f32`.
 *
 * @param residual residual input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun alphar(residual: ResidualF32, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.alphar(residual, delta, tau)

/**
 * power terms.
 *
 * C function: `rm_helmholtz_power_terms`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun powerTerms(terms: Array<PowerTerm>, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.powerTerms(terms, delta, tau)

/**
 * power terms.
 *
 * C function: `rm_helmholtz_power_terms_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun powerTerms(terms: Array<PowerTermF32>, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.powerTerms(terms, delta, tau)

/**
 * gauss terms.
 *
 * C function: `rm_helmholtz_gauss_terms`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun gaussTerms(terms: Array<GaussTerm>, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.gaussTerms(terms, delta, tau)

/**
 * gauss terms.
 *
 * C function: `rm_helmholtz_gauss_terms_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun gaussTerms(terms: Array<GaussTermF32>, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.gaussTerms(terms, delta, tau)

/**
 * nonanalytic terms.
 *
 * C function: `rm_helmholtz_nonanalytic_terms`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun nonanalyticTerms(terms: Array<NonanalyticTerm>, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.nonanalyticTerms(terms, delta, tau)

/**
 * nonanalytic terms.
 *
 * C function: `rm_helmholtz_nonanalytic_terms_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun nonanalyticTerms(terms: Array<NonanalyticTermF32>, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.nonanalyticTerms(terms, delta, tau)

/**
 * Decode a C error.
 *
 * C function: `rm_helmholtz_error_kind`.
 *
 * @param code encoded C error
 * @return error category /
 * @throws HelmholtzException when the library rejects the call
 */
fun errorKind(code: Int): ErrorKind =
    JavaHelmholtz.errorKind(code)

/**
 * Decode a C error name.
 *
 * C function: `rm_helmholtz_error_kind_name`.
 *
 * @param code encoded C error
 * @return category name /
 * @throws HelmholtzException when the library rejects the call
 */
fun errorKindName(code: Int): String =
    JavaHelmholtz.errorKindName(code)

/**
 * Library version.
 *
 * C function: `rm_helmholtz_version`.
 *
 * @return native library version /
 * @throws HelmholtzException when the library rejects the call
 */
fun version(): String =
    JavaHelmholtz.version()

/**
 * ancillary pressure.
 *
 * C function: `rm_helmholtz_ancillary_pressure`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressure(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryPressure(terms, tCrit, pCrit, t)

/**
 * ancillary liquid density.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryLiquidDensity(terms, tCrit, rhoCrit, t)

/**
 * ancillary vapor density.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryVaporDensity(terms, tCrit, rhoCrit, t)

/**
 * state.
 *
 * C function: `rm_helmholtz_state`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @return StateValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun state(fluid: Fluid, t: Double, rho: Double): StateValues =
    JavaHelmholtz.state(fluid, t, rho)

/**
 * density pt.
 *
 * C function: `rm_helmholtz_density_pt`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param phase phase input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun densityPt(fluid: Fluid, p: Double, t: Double, phase: Int): Double =
    JavaHelmholtz.densityPt(fluid, p, t, phase)

/**
 * flash pt.
 *
 * C function: `rm_helmholtz_flash_pt`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return FlashValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPt(fluid: Fluid, p: Double, t: Double): FlashValues =
    JavaHelmholtz.flashPt(fluid, p, t)

/**
 * saturation t.
 *
 * C function: `rm_helmholtz_saturation_t`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return SaturationValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationT(fluid: Fluid, t: Double, rhoL0: Double, vaporStart: Double): SaturationValues =
    JavaHelmholtz.saturationT(fluid, t, rhoL0, vaporStart)

/**
 * saturation p.
 *
 * C function: `rm_helmholtz_saturation_p`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return SaturationPValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationP(fluid: Fluid, p: Double, t0: Double, rhoL0: Double, vaporStart: Double): SaturationPValues =
    JavaHelmholtz.saturationP(fluid, p, t0, rhoL0, vaporStart)

/**
 * virial b.
 *
 * C function: `rm_helmholtz_virial_b`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialB(fluid: Fluid, t: Double): Double =
    JavaHelmholtz.virialB(fluid, t)

/**
 * virial c.
 *
 * C function: `rm_helmholtz_virial_c`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialC(fluid: Fluid, t: Double): Double =
    JavaHelmholtz.virialC(fluid, t)

/**
 * boyle temperature.
 *
 * C function: `rm_helmholtz_boyle_temperature`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun boyleTemperature(fluid: Fluid, tLo: Double, tHi: Double): Double =
    JavaHelmholtz.boyleTemperature(fluid, tLo, tHi)

/**
 * ancillary pressure.
 *
 * C function: `rm_helmholtz_ancillary_pressure_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressure(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryPressure(terms, tCrit, pCrit, t)

/**
 * ancillary liquid density.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensity(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryLiquidDensity(terms, tCrit, rhoCrit, t)

/**
 * ancillary vapor density.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensity(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryVaporDensity(terms, tCrit, rhoCrit, t)

/**
 * state.
 *
 * C function: `rm_helmholtz_state_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @return StateValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun state(fluid: FluidF32, t: Float, rho: Float): StateValuesF32 =
    JavaHelmholtz.state(fluid, t, rho)

/**
 * density pt.
 *
 * C function: `rm_helmholtz_density_pt_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param phase phase input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun densityPt(fluid: FluidF32, p: Float, t: Float, phase: Int): Float =
    JavaHelmholtz.densityPt(fluid, p, t, phase)

/**
 * flash pt.
 *
 * C function: `rm_helmholtz_flash_pt_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return FlashValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPt(fluid: FluidF32, p: Float, t: Float): FlashValuesF32 =
    JavaHelmholtz.flashPt(fluid, p, t)

/**
 * saturation t.
 *
 * C function: `rm_helmholtz_saturation_t_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return SaturationValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationT(fluid: FluidF32, t: Float, rhoL0: Float, vaporStart: Float): SaturationValuesF32 =
    JavaHelmholtz.saturationT(fluid, t, rhoL0, vaporStart)

/**
 * saturation p.
 *
 * C function: `rm_helmholtz_saturation_p_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return SaturationPValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationP(fluid: FluidF32, p: Float, t0: Float, rhoL0: Float, vaporStart: Float): SaturationPValuesF32 =
    JavaHelmholtz.saturationP(fluid, p, t0, rhoL0, vaporStart)

/**
 * virial b.
 *
 * C function: `rm_helmholtz_virial_b_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialB(fluid: FluidF32, t: Float): Float =
    JavaHelmholtz.virialB(fluid, t)

/**
 * virial c.
 *
 * C function: `rm_helmholtz_virial_c_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialC(fluid: FluidF32, t: Float): Float =
    JavaHelmholtz.virialC(fluid, t)

/**
 * boyle temperature.
 *
 * C function: `rm_helmholtz_boyle_temperature_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun boyleTemperature(fluid: FluidF32, tLo: Float, tHi: Float): Float =
    JavaHelmholtz.boyleTemperature(fluid, tLo, tHi)

/**
 * surface tension.
 *
 * C function: `rm_helmholtz_surface_tension`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTension(terms: Array<AncillaryTerm>, tCrit: Double, t: Double): Double =
    JavaHelmholtz.surfaceTension(terms, tCrit, t)

/**
 * surface tension dt.
 *
 * C function: `rm_helmholtz_surface_tension_dt`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTensionDt(terms: Array<AncillaryTerm>, tCrit: Double, t: Double): Double =
    JavaHelmholtz.surfaceTensionDt(terms, tCrit, t)

/**
 * ancillary pressure dt.
 *
 * C function: `rm_helmholtz_ancillary_pressure_dt`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressureDt(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryPressureDt(terms, tCrit, pCrit, t)

/**
 * ancillary liquid density dt.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_dt`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryLiquidDensityDt(terms, tCrit, rhoCrit, t)

/**
 * ancillary vapor density dt.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_dt`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Double): Double =
    JavaHelmholtz.ancillaryVaporDensityDt(terms, tCrit, rhoCrit, t)

/**
 * ancillary temperature.
 *
 * C function: `rm_helmholtz_ancillary_temperature`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param tMin tMin input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryTemperature(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, tMin: Double, p: Double): Double =
    JavaHelmholtz.ancillaryTemperature(terms, tCrit, pCrit, tMin, p)

/**
 * sinh cosh terms.
 *
 * C function: `rm_helmholtz_sinh_cosh_terms`.
 *
 * @param sinh sinh input or derivative output; molar SI units
 * @param cosh cosh input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun sinhCoshTerms(sinh: Array<PlanckEinstein>, cosh: Array<PlanckEinstein>, tau: Double): Derivs =
    JavaHelmholtz.sinhCoshTerms(sinh, cosh, tau)

/**
 * double exp terms.
 *
 * C function: `rm_helmholtz_double_exp_terms`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun doubleExpTerms(terms: Array<DoubleExpTerm>, delta: Double, tau: Double): Derivs =
    JavaHelmholtz.doubleExpTerms(terms, delta, tau)

/**
 * spinodal densities.
 *
 * C function: `rm_helmholtz_spinodal_densities`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return Spinodal result
 * @throws HelmholtzException when the library rejects the call
 */
fun spinodalDensities(fluid: Fluid, t: Double): Spinodal =
    JavaHelmholtz.spinodalDensities(fluid, t)

/**
 * saturation p from ancillary.
 *
 * C function: `rm_helmholtz_saturation_p_from_ancillary`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param pressure pressure input or derivative output; molar SI units
 * @param liquid liquid input or derivative output; molar SI units
 * @param vapor vapor input or derivative output; molar SI units
 * @param tMin tMin input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @return SaturationPValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationPFromAncillary(fluid: Fluid, pressure: Array<AncillaryTerm>, liquid: Array<AncillaryTerm>, vapor: Array<AncillaryTerm>, tMin: Double, p: Double): SaturationPValues =
    JavaHelmholtz.saturationPFromAncillary(fluid, pressure, liquid, vapor, tMin, p)

/**
 * surface tension.
 *
 * C function: `rm_helmholtz_surface_tension_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTension(terms: Array<AncillaryTermF32>, tCrit: Float, t: Float): Float =
    JavaHelmholtz.surfaceTension(terms, tCrit, t)

/**
 * surface tension dt.
 *
 * C function: `rm_helmholtz_surface_tension_dt_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTensionDt(terms: Array<AncillaryTermF32>, tCrit: Float, t: Float): Float =
    JavaHelmholtz.surfaceTensionDt(terms, tCrit, t)

/**
 * ancillary pressure dt.
 *
 * C function: `rm_helmholtz_ancillary_pressure_dt_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressureDt(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryPressureDt(terms, tCrit, pCrit, t)

/**
 * ancillary liquid density dt.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_dt_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensityDt(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryLiquidDensityDt(terms, tCrit, rhoCrit, t)

/**
 * ancillary vapor density dt.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_dt_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param rhoCrit rhoCrit input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensityDt(terms: Array<AncillaryTermF32>, tCrit: Float, rhoCrit: Float, t: Float): Float =
    JavaHelmholtz.ancillaryVaporDensityDt(terms, tCrit, rhoCrit, t)

/**
 * ancillary temperature.
 *
 * C function: `rm_helmholtz_ancillary_temperature_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param tCrit tCrit input or derivative output; molar SI units
 * @param pCrit pCrit input or derivative output; molar SI units
 * @param tMin tMin input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryTemperature(terms: Array<AncillaryTermF32>, tCrit: Float, pCrit: Float, tMin: Float, p: Float): Float =
    JavaHelmholtz.ancillaryTemperature(terms, tCrit, pCrit, tMin, p)

/**
 * sinh cosh terms.
 *
 * C function: `rm_helmholtz_sinh_cosh_terms_f32`.
 *
 * @param sinh sinh input or derivative output; molar SI units
 * @param cosh cosh input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun sinhCoshTerms(sinh: Array<PlanckEinsteinF32>, cosh: Array<PlanckEinsteinF32>, tau: Float): DerivsF32 =
    JavaHelmholtz.sinhCoshTerms(sinh, cosh, tau)

/**
 * double exp terms.
 *
 * C function: `rm_helmholtz_double_exp_terms_f32`.
 *
 * @param terms terms input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun doubleExpTerms(terms: Array<DoubleExpTermF32>, delta: Float, tau: Float): DerivsF32 =
    JavaHelmholtz.doubleExpTerms(terms, delta, tau)

/**
 * spinodal densities.
 *
 * C function: `rm_helmholtz_spinodal_densities_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return SpinodalF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun spinodalDensities(fluid: FluidF32, t: Float): SpinodalF32 =
    JavaHelmholtz.spinodalDensities(fluid, t)

/**
 * saturation p from ancillary.
 *
 * C function: `rm_helmholtz_saturation_p_from_ancillary_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param pressure pressure input or derivative output; molar SI units
 * @param liquid liquid input or derivative output; molar SI units
 * @param vapor vapor input or derivative output; molar SI units
 * @param tMin tMin input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @return SaturationPValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationPFromAncillary(fluid: FluidF32, pressure: Array<AncillaryTermF32>, liquid: Array<AncillaryTermF32>, vapor: Array<AncillaryTermF32>, tMin: Float, p: Float): SaturationPValuesF32 =
    JavaHelmholtz.saturationPFromAncillary(fluid, pressure, liquid, vapor, tMin, p)

/**
 * critical point.
 *
 * C function: `rm_helmholtz_critical_point`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rho0 rho0 input or derivative output; molar SI units
 * @return CriticalPointValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun criticalPoint(fluid: Fluid, t0: Double, rho0: Double): CriticalPointValues =
    JavaHelmholtz.criticalPoint(fluid, t0, rho0)

/**
 * saturation t from ancillary.
 *
 * C function: `rm_helmholtz_saturation_t_from_ancillary`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param liquid liquid input or derivative output; molar SI units
 * @param vapor vapor input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return SaturationValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationTFromAncillary(fluid: Fluid, liquid: Array<AncillaryTerm>, vapor: Array<AncillaryTerm>, t: Double): SaturationValues =
    JavaHelmholtz.saturationTFromAncillary(fluid, liquid, vapor, t)

/**
 * saturation t from spinodal.
 *
 * C function: `rm_helmholtz_saturation_t_from_spinodal`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return SaturationValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationTFromSpinodal(fluid: Fluid, t: Double): SaturationValues =
    JavaHelmholtz.saturationTFromSpinodal(fluid, t)

/**
 * critical point.
 *
 * C function: `rm_helmholtz_critical_point_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rho0 rho0 input or derivative output; molar SI units
 * @return CriticalPointValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun criticalPoint(fluid: FluidF32, t0: Float, rho0: Float): CriticalPointValuesF32 =
    JavaHelmholtz.criticalPoint(fluid, t0, rho0)

/**
 * saturation t from ancillary.
 *
 * C function: `rm_helmholtz_saturation_t_from_ancillary_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param liquid liquid input or derivative output; molar SI units
 * @param vapor vapor input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return SaturationValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationTFromAncillary(fluid: FluidF32, liquid: Array<AncillaryTermF32>, vapor: Array<AncillaryTermF32>, t: Float): SaturationValuesF32 =
    JavaHelmholtz.saturationTFromAncillary(fluid, liquid, vapor, t)

/**
 * saturation t from spinodal.
 *
 * C function: `rm_helmholtz_saturation_t_from_spinodal_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return SaturationValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationTFromSpinodal(fluid: FluidF32, t: Float): SaturationValuesF32 =
    JavaHelmholtz.saturationTFromSpinodal(fluid, t)

/**
 * state derived.
 *
 * C function: `rm_helmholtz_state_derived`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @return StateDerivedValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun stateDerived(fluid: Fluid, t: Double, rho: Double): StateDerivedValues =
    JavaHelmholtz.stateDerived(fluid, t, rho)

/**
 * vaporization.
 *
 * C function: `rm_helmholtz_vaporization`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param rhoV0 rhoV0 input or derivative output; molar SI units
 * @return VaporizationValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun vaporization(fluid: Fluid, t: Double, rhoL0: Double, rhoV0: Double): VaporizationValues =
    JavaHelmholtz.vaporization(fluid, t, rhoL0, rhoV0)

/**
 * saturation slopes.
 *
 * C function: `rm_helmholtz_saturation_slopes`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param liquid0 liquid0 input or derivative output; molar SI units
 * @param vapor0 vapor0 input or derivative output; molar SI units
 * @return SaturationSlopesValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationSlopes(fluid: Fluid, t: Double, liquid0: Double, vapor0: Double): SaturationSlopesValues =
    JavaHelmholtz.saturationSlopes(fluid, t, liquid0, vapor0)

/**
 * flash ph.
 *
 * C function: `rm_helmholtz_flash_ph`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param h h input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return PxFlash result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPh(fluid: Fluid, p: Double, h: Double, tLo: Double, tHi: Double): PxFlash =
    JavaHelmholtz.flashPh(fluid, p, h, tLo, tHi)

/**
 * flash ps.
 *
 * C function: `rm_helmholtz_flash_ps`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param s s input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return PxFlash result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPs(fluid: Fluid, p: Double, s: Double, tLo: Double, tHi: Double): PxFlash =
    JavaHelmholtz.flashPs(fluid, p, s, tLo, tHi)

/**
 * flash tq.
 *
 * C function: `rm_helmholtz_flash_tq`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param quality quality input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return QualityFlash result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashTq(fluid: Fluid, t: Double, quality: Double, rhoL0: Double, vaporStart: Double): QualityFlash =
    JavaHelmholtz.flashTq(fluid, t, quality, rhoL0, vaporStart)

/**
 * flash pq.
 *
 * C function: `rm_helmholtz_flash_pq`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param quality quality input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return QualityFlash result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPq(fluid: Fluid, p: Double, quality: Double, t0: Double, rhoL0: Double, vaporStart: Double): QualityFlash =
    JavaHelmholtz.flashPq(fluid, p, quality, t0, rhoL0, vaporStart)

/**
 * flash trho.
 *
 * C function: `rm_helmholtz_flash_trho`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return DensityFlash result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashTrho(fluid: Fluid, t: Double, rho: Double, rhoL0: Double, vaporStart: Double): DensityFlash =
    JavaHelmholtz.flashTrho(fluid, t, rho, rhoL0, vaporStart)

/**
 * virial b dt.
 *
 * C function: `rm_helmholtz_virial_b_dt`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialBDt(fluid: Fluid, t: Double): Double =
    JavaHelmholtz.virialBDt(fluid, t)

/**
 * joule thomson zero density.
 *
 * C function: `rm_helmholtz_joule_thomson_zero_density`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun jouleThomsonZeroDensity(fluid: Fluid, t: Double): Double =
    JavaHelmholtz.jouleThomsonZeroDensity(fluid, t)

/**
 * joule thomson inversion zero density.
 *
 * C function: `rm_helmholtz_joule_thomson_inversion_zero_density`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return double result
 * @throws HelmholtzException when the library rejects the call
 */
fun jouleThomsonInversionZeroDensity(fluid: Fluid, tLo: Double, tHi: Double): Double =
    JavaHelmholtz.jouleThomsonInversionZeroDensity(fluid, tLo, tHi)

/**
 * state derived.
 *
 * C function: `rm_helmholtz_state_derived_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @return StateDerivedValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun stateDerived(fluid: FluidF32, t: Float, rho: Float): StateDerivedValuesF32 =
    JavaHelmholtz.stateDerived(fluid, t, rho)

/**
 * vaporization.
 *
 * C function: `rm_helmholtz_vaporization_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param rhoV0 rhoV0 input or derivative output; molar SI units
 * @return VaporizationValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun vaporization(fluid: FluidF32, t: Float, rhoL0: Float, rhoV0: Float): VaporizationValuesF32 =
    JavaHelmholtz.vaporization(fluid, t, rhoL0, rhoV0)

/**
 * saturation slopes.
 *
 * C function: `rm_helmholtz_saturation_slopes_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param liquid0 liquid0 input or derivative output; molar SI units
 * @param vapor0 vapor0 input or derivative output; molar SI units
 * @return SaturationSlopesValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun saturationSlopes(fluid: FluidF32, t: Float, liquid0: Float, vapor0: Float): SaturationSlopesValuesF32 =
    JavaHelmholtz.saturationSlopes(fluid, t, liquid0, vapor0)

/**
 * flash ph.
 *
 * C function: `rm_helmholtz_flash_ph_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param h h input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return PxFlashF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPh(fluid: FluidF32, p: Float, h: Float, tLo: Float, tHi: Float): PxFlashF32 =
    JavaHelmholtz.flashPh(fluid, p, h, tLo, tHi)

/**
 * flash ps.
 *
 * C function: `rm_helmholtz_flash_ps_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param s s input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return PxFlashF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPs(fluid: FluidF32, p: Float, s: Float, tLo: Float, tHi: Float): PxFlashF32 =
    JavaHelmholtz.flashPs(fluid, p, s, tLo, tHi)

/**
 * flash tq.
 *
 * C function: `rm_helmholtz_flash_tq_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param quality quality input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return QualityFlashF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashTq(fluid: FluidF32, t: Float, quality: Float, rhoL0: Float, vaporStart: Float): QualityFlashF32 =
    JavaHelmholtz.flashTq(fluid, t, quality, rhoL0, vaporStart)

/**
 * flash pq.
 *
 * C function: `rm_helmholtz_flash_pq_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param p p input or derivative output; molar SI units
 * @param quality quality input or derivative output; molar SI units
 * @param t0 t0 input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return QualityFlashF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashPq(fluid: FluidF32, p: Float, quality: Float, t0: Float, rhoL0: Float, vaporStart: Float): QualityFlashF32 =
    JavaHelmholtz.flashPq(fluid, p, quality, t0, rhoL0, vaporStart)

/**
 * flash trho.
 *
 * C function: `rm_helmholtz_flash_trho_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @param rho rho input or derivative output; molar SI units
 * @param rhoL0 rhoL0 input or derivative output; molar SI units
 * @param vaporStart vaporStart input or derivative output; molar SI units
 * @return DensityFlashF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun flashTrho(fluid: FluidF32, t: Float, rho: Float, rhoL0: Float, vaporStart: Float): DensityFlashF32 =
    JavaHelmholtz.flashTrho(fluid, t, rho, rhoL0, vaporStart)

/**
 * virial b dt.
 *
 * C function: `rm_helmholtz_virial_b_dt_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun virialBDt(fluid: FluidF32, t: Float): Float =
    JavaHelmholtz.virialBDt(fluid, t)

/**
 * joule thomson zero density.
 *
 * C function: `rm_helmholtz_joule_thomson_zero_density_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param t t input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun jouleThomsonZeroDensity(fluid: FluidF32, t: Float): Float =
    JavaHelmholtz.jouleThomsonZeroDensity(fluid, t)

/**
 * joule thomson inversion zero density.
 *
 * C function: `rm_helmholtz_joule_thomson_inversion_zero_density_f32`.
 *
 * @param fluid fluid input or derivative output; molar SI units
 * @param tLo tLo input or derivative output; molar SI units
 * @param tHi tHi input or derivative output; molar SI units
 * @return float result
 * @throws HelmholtzException when the library rejects the call
 */
fun jouleThomsonInversionZeroDensity(fluid: FluidF32, tLo: Float, tHi: Float): Float =
    JavaHelmholtz.jouleThomsonInversionZeroDensity(fluid, tLo, tHi)

/**
 * reducing gerg.
 *
 * C function: `rm_helmholtz_reducing_gerg`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pure pure input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param dtDx dtDx input or derivative output; molar SI units
 * @param drhoDx drhoDx input or derivative output; molar SI units
 * @return Reducing result
 * @throws HelmholtzException when the library rejects the call
 */
fun reducingGerg(x: DoubleArray, pure: Array<PureCritical>, pairs: Array<GergPair>, dtDx: DoubleArray, drhoDx: DoubleArray): Reducing =
    JavaHelmholtz.reducingGerg(x, pure, pairs, dtDx, drhoDx)

/**
 * reducing gerg.
 *
 * C function: `rm_helmholtz_reducing_gerg_f32`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pure pure input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param dtDx dtDx input or derivative output; molar SI units
 * @param drhoDx drhoDx input or derivative output; molar SI units
 * @return ReducingF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun reducingGerg(x: FloatArray, pure: Array<PureCriticalF32>, pairs: Array<GergPairF32>, dtDx: FloatArray, drhoDx: FloatArray): ReducingF32 =
    JavaHelmholtz.reducingGerg(x, pure, pairs, dtDx, drhoDx)

/**
 * reducing lj.
 *
 * C function: `rm_helmholtz_reducing_lj`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pure pure input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param dtDx dtDx input or derivative output; molar SI units
 * @param drhoDx drhoDx input or derivative output; molar SI units
 * @return Reducing result
 * @throws HelmholtzException when the library rejects the call
 */
fun reducingLj(x: DoubleArray, pure: Array<PureCritical>, pairs: Array<LjPair>, dtDx: DoubleArray, drhoDx: DoubleArray): Reducing =
    JavaHelmholtz.reducingLj(x, pure, pairs, dtDx, drhoDx)

/**
 * reducing lj.
 *
 * C function: `rm_helmholtz_reducing_lj_f32`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pure pure input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param dtDx dtDx input or derivative output; molar SI units
 * @param drhoDx drhoDx input or derivative output; molar SI units
 * @return ReducingF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun reducingLj(x: FloatArray, pure: Array<PureCriticalF32>, pairs: Array<LjPairF32>, dtDx: FloatArray, drhoDx: FloatArray): ReducingF32 =
    JavaHelmholtz.reducingLj(x, pure, pairs, dtDx, drhoDx)

/**
 * mixture alpha.
 *
 * C function: `rm_helmholtz_mixture_alpha`.
 *
 * @param x x input or derivative output; molar SI units
 * @param components components input or derivative output; molar SI units
 * @param reducing reducing input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param idealDx idealDx input or derivative output; molar SI units
 * @param residualDx residualDx input or derivative output; molar SI units
 * @return MixtureValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun mixtureAlpha(x: DoubleArray, components: Array<Component>, reducing: Reducing, delta: Double, tau: Double, idealDx: DoubleArray, residualDx: DoubleArray): MixtureValues =
    JavaHelmholtz.mixtureAlpha(x, components, reducing, delta, tau, idealDx, residualDx)

/**
 * mixture alpha.
 *
 * C function: `rm_helmholtz_mixture_alpha_f32`.
 *
 * @param x x input or derivative output; molar SI units
 * @param components components input or derivative output; molar SI units
 * @param reducing reducing input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param idealDx idealDx input or derivative output; molar SI units
 * @param residualDx residualDx input or derivative output; molar SI units
 * @return MixtureValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun mixtureAlpha(x: FloatArray, components: Array<ComponentF32>, reducing: ReducingF32, delta: Float, tau: Float, idealDx: FloatArray, residualDx: FloatArray): MixtureValuesF32 =
    JavaHelmholtz.mixtureAlpha(x, components, reducing, delta, tau, idealDx, residualDx)

/**
 * departure.
 *
 * C function: `rm_helmholtz_departure`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param dx dx input or derivative output; molar SI units
 * @return Derivs result
 * @throws HelmholtzException when the library rejects the call
 */
fun departure(x: DoubleArray, pairs: Array<DeparturePair>, delta: Double, tau: Double, dx: DoubleArray): Derivs =
    JavaHelmholtz.departure(x, pairs, delta, tau, dx)

/**
 * departure.
 *
 * C function: `rm_helmholtz_departure_f32`.
 *
 * @param x x input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param dx dx input or derivative output; molar SI units
 * @return DerivsF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun departure(x: FloatArray, pairs: Array<DeparturePairF32>, delta: Float, tau: Float, dx: FloatArray): DerivsF32 =
    JavaHelmholtz.departure(x, pairs, delta, tau, dx)

/**
 * mixture alpha departure.
 *
 * C function: `rm_helmholtz_mixture_alpha_departure`.
 *
 * @param x x input or derivative output; molar SI units
 * @param components components input or derivative output; molar SI units
 * @param reducing reducing input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param idealDx idealDx input or derivative output; molar SI units
 * @param residualDx residualDx input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @return MixtureValues result
 * @throws HelmholtzException when the library rejects the call
 */
fun mixtureAlphaDeparture(x: DoubleArray, components: Array<Component>, reducing: Reducing, delta: Double, tau: Double, idealDx: DoubleArray, residualDx: DoubleArray, pairs: Array<DeparturePair>): MixtureValues =
    JavaHelmholtz.mixtureAlphaDeparture(x, components, reducing, delta, tau, idealDx, residualDx, pairs)

/**
 * mixture alpha departure.
 *
 * C function: `rm_helmholtz_mixture_alpha_departure_f32`.
 *
 * @param x x input or derivative output; molar SI units
 * @param components components input or derivative output; molar SI units
 * @param reducing reducing input or derivative output; molar SI units
 * @param delta delta input or derivative output; molar SI units
 * @param tau tau input or derivative output; molar SI units
 * @param idealDx idealDx input or derivative output; molar SI units
 * @param residualDx residualDx input or derivative output; molar SI units
 * @param pairs pairs input or derivative output; molar SI units
 * @return MixtureValuesF32 result
 * @throws HelmholtzException when the library rejects the call
 */
fun mixtureAlphaDeparture(x: FloatArray, components: Array<ComponentF32>, reducing: ReducingF32, delta: Float, tau: Float, idealDx: FloatArray, residualDx: FloatArray, pairs: Array<DeparturePairF32>): MixtureValuesF32 =
    JavaHelmholtz.mixtureAlphaDeparture(x, components, reducing, delta, tau, idealDx, residualDx, pairs)

/**
 * water viscosity.
 *
 * C function: `rm_helmholtz_water_viscosity`.
 *
 * @param t K, finite and positive
 * @param rho kg/m3, finite and nonnegative
 * @return Pa s
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosity(t: Double, rho: Double): Double =
    JavaHelmholtz.waterViscosity(t, rho)

/**
 * water viscosity enhanced.
 *
 * C function: `rm_helmholtz_water_viscosity_enhanced`.
 *
 * @param t K
 * @param rho kg/m3
 * @param drhoDp kg/(m3 Pa), finite and nonnegative
 * @param drhoDpRef kg/(m3 Pa) at 970.644 K
 * @return Pa s
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosityEnhanced(t: Double, rho: Double, drhoDp: Double, drhoDpRef: Double): Double =
    JavaHelmholtz.waterViscosityEnhanced(t, rho, drhoDp, drhoDpRef)

/**
 * water conductivity.
 *
 * C function: `rm_helmholtz_water_conductivity`.
 *
 * @param t K, finite and positive
 * @param rho kg/m3, finite and nonnegative
 * @return W/(m K)
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivity(t: Double, rho: Double): Double =
    JavaHelmholtz.waterConductivity(t, rho)

/**
 * water conductivity enhanced.
 *
 * C function: `rm_helmholtz_water_conductivity_enhanced`.
 *
 * @param t K
 * @param rho kg/m3
 * @param critical EOS inputs; cp >= cv > 0, viscosity > 0, derivatives >= 0
 * @return W/(m K)
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivityEnhanced(t: Double, rho: Double, critical: WaterConductivityCritical): Double =
    JavaHelmholtz.waterConductivityEnhanced(t, rho, critical)

/**
 * melting pressure.
 *
 * C function: `rm_helmholtz_melting_pressure`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @param t K, inside the ice melting range
 * @return Pa
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingPressure(ice: Int, t: Double): Double =
    JavaHelmholtz.meltingPressure(ice, t)

/**
 * melting range.
 *
 * C function: `rm_helmholtz_melting_range`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @return K bounds
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingRange(ice: Int): MeltingRangeValues =
    JavaHelmholtz.meltingRange(ice)

/**
 * sublimation pressure.
 *
 * C function: `rm_helmholtz_sublimation_pressure`.
 *
 * @param t K, 50 to 273.16 inclusive
 * @return Pa
 * @throws HelmholtzException when the library rejects the call
 */
fun sublimationPressure(t: Double): Double =
    JavaHelmholtz.sublimationPressure(t)

/**
 * water viscosity.
 *
 * C function: `rm_helmholtz_water_viscosity_f32`.
 *
 * @param t K, finite and positive
 * @param rho kg/m3, finite and nonnegative
 * @return Pa s
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosity(t: Float, rho: Float): Float =
    JavaHelmholtz.waterViscosity(t, rho)

/**
 * water viscosity enhanced.
 *
 * C function: `rm_helmholtz_water_viscosity_enhanced_f32`.
 *
 * @param t K
 * @param rho kg/m3
 * @param drhoDp kg/(m3 Pa), finite and nonnegative
 * @param drhoDpRef kg/(m3 Pa) at 970.644 K
 * @return Pa s
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosityEnhanced(t: Float, rho: Float, drhoDp: Float, drhoDpRef: Float): Float =
    JavaHelmholtz.waterViscosityEnhanced(t, rho, drhoDp, drhoDpRef)

/**
 * water conductivity.
 *
 * C function: `rm_helmholtz_water_conductivity_f32`.
 *
 * @param t K, finite and positive
 * @param rho kg/m3, finite and nonnegative
 * @return W/(m K)
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivity(t: Float, rho: Float): Float =
    JavaHelmholtz.waterConductivity(t, rho)

/**
 * water conductivity enhanced.
 *
 * C function: `rm_helmholtz_water_conductivity_enhanced_f32`.
 *
 * @param t K
 * @param rho kg/m3
 * @param critical EOS inputs; cp >= cv > 0, viscosity > 0, derivatives >= 0
 * @return W/(m K)
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivityEnhanced(t: Float, rho: Float, critical: WaterConductivityCriticalF32): Float =
    JavaHelmholtz.waterConductivityEnhanced(t, rho, critical)

/**
 * melting pressure.
 *
 * C function: `rm_helmholtz_melting_pressure_f32`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @param t K, inside the ice melting range
 * @return Pa
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingPressure(ice: Int, t: Float): Float =
    JavaHelmholtz.meltingPressure(ice, t)

/**
 * melting range.
 *
 * C function: `rm_helmholtz_melting_range_f32`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @param precision single precision selector; value ignored
 * @return K bounds
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingRange(ice: Int, precision: Float): MeltingRangeValuesF32 =
    JavaHelmholtz.meltingRange(ice, precision)

/**
 * sublimation pressure.
 *
 * C function: `rm_helmholtz_sublimation_pressure_f32`.
 *
 * @param t K, 50 to 273.16 inclusive
 * @return Pa
 * @throws HelmholtzException when the library rejects the call
 */
fun sublimationPressure(t: Float): Float =
    JavaHelmholtz.sublimationPressure(t)

/**
 * Measured form of ancillary_pressure: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_pressure_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param pCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressure(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryPressure(terms, tCrit, pCrit, t)

/**
 * Propagate uncertainty of ancillary_pressure through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_pressure_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param pCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressurePropagate(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryPressurePropagate(terms, tCrit, pCrit, value, stdDev, correlation)

/**
 * Measured form of ancillary_pressure_dt: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_pressure_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param pCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressureDt(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryPressureDt(terms, tCrit, pCrit, t)

/**
 * Propagate uncertainty of ancillary_pressure_dt through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_pressure_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param pCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryPressureDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, pCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryPressureDtPropagate(terms, tCrit, pCrit, value, stdDev, correlation)

/**
 * Measured form of ancillary_liquid_density: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryLiquidDensity(terms, tCrit, rhoCrit, t)

/**
 * Propagate uncertainty of ancillary_liquid_density through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensityPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryLiquidDensityPropagate(terms, tCrit, rhoCrit, value, stdDev, correlation)

/**
 * Measured form of ancillary_liquid_density_dt: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryLiquidDensityDt(terms, tCrit, rhoCrit, t)

/**
 * Propagate uncertainty of ancillary_liquid_density_dt through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_liquid_density_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryLiquidDensityDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryLiquidDensityDtPropagate(terms, tCrit, rhoCrit, value, stdDev, correlation)

/**
 * Measured form of ancillary_vapor_density: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensity(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryVaporDensity(terms, tCrit, rhoCrit, t)

/**
 * Propagate uncertainty of ancillary_vapor_density through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensityPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryVaporDensityPropagate(terms, tCrit, rhoCrit, value, stdDev, correlation)

/**
 * Measured form of ancillary_vapor_density_dt: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensityDt(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.ancillaryVaporDensityDt(terms, tCrit, rhoCrit, t)

/**
 * Propagate uncertainty of ancillary_vapor_density_dt through the C export on arrays.
 *
 * C function: `rm_helmholtz_ancillary_vapor_density_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param rhoCrit critical value, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun ancillaryVaporDensityDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, rhoCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.ancillaryVaporDensityDtPropagate(terms, tCrit, rhoCrit, value, stdDev, correlation)

/**
 * Measured form of surface_tension: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_surface_tension_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTension(terms: Array<AncillaryTerm>, tCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.surfaceTension(terms, tCrit, t)

/**
 * Propagate uncertainty of surface_tension through the C export on arrays.
 *
 * C function: `rm_helmholtz_surface_tension_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTensionPropagate(terms: Array<AncillaryTerm>, tCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.surfaceTensionPropagate(terms, tCrit, value, stdDev, correlation)

/**
 * Measured form of surface_tension_dt: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_surface_tension_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTensionDt(terms: Array<AncillaryTerm>, tCrit: Double, t: Measured): Uncertain =
    JavaHelmholtz.surfaceTensionDt(terms, tCrit, t)

/**
 * Propagate uncertainty of surface_tension_dt through the C export on arrays.
 *
 * C function: `rm_helmholtz_surface_tension_dt_propagate`.
 *
 * @param terms ancillary terms
 * @param tCrit critical temperature, exact
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun surfaceTensionDtPropagate(terms: Array<AncillaryTerm>, tCrit: Double, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.surfaceTensionDtPropagate(terms, tCrit, value, stdDev, correlation)

/**
 * Measured form of water_viscosity: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_water_viscosity_propagate`.
 *
 * @param t measured input t
 * @param rho measured input rho
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosity(t: Measured, rho: Measured): Uncertain =
    JavaHelmholtz.waterViscosity(t, rho)

/**
 * Propagate uncertainty of water_viscosity through the C export on arrays.
 *
 * C function: `rm_helmholtz_water_viscosity_propagate`.
 *
 * @param value input values, in the order t, rho
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.waterViscosityPropagate(value, stdDev, correlation)

/**
 * Measured form of water_viscosity_enhanced: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_water_viscosity_enhanced_propagate`.
 *
 * @param t measured input t
 * @param rho measured input rho
 * @param drhoDp measured input drho_dp
 * @param drhoDpRef measured input drho_dp_ref
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosityEnhanced(t: Measured, rho: Measured, drhoDp: Measured, drhoDpRef: Measured): Uncertain =
    JavaHelmholtz.waterViscosityEnhanced(t, rho, drhoDp, drhoDpRef)

/**
 * Propagate uncertainty of water_viscosity_enhanced through the C export on arrays.
 *
 * C function: `rm_helmholtz_water_viscosity_enhanced_propagate`.
 *
 * @param value input values, in the order t, rho, drho_dp, drho_dp_ref
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterViscosityEnhancedPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.waterViscosityEnhancedPropagate(value, stdDev, correlation)

/**
 * Measured form of water_conductivity: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_water_conductivity_propagate`.
 *
 * @param t measured input t
 * @param rho measured input rho
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivity(t: Measured, rho: Measured): Uncertain =
    JavaHelmholtz.waterConductivity(t, rho)

/**
 * Propagate uncertainty of water_conductivity through the C export on arrays.
 *
 * C function: `rm_helmholtz_water_conductivity_propagate`.
 *
 * @param value input values, in the order t, rho
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivityPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.waterConductivityPropagate(value, stdDev, correlation)

/**
 * Measured form of water_conductivity_enhanced: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_water_conductivity_enhanced_propagate`.
 *
 * @param t measured input t
 * @param rho measured input rho
 * @param cp measured input cp
 * @param cv measured input cv
 * @param viscosity measured input viscosity
 * @param drhoDp measured input drho_dp
 * @param drhoDpRef measured input drho_dp_ref
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivityEnhanced(t: Measured, rho: Measured, cp: Measured, cv: Measured, viscosity: Measured, drhoDp: Measured, drhoDpRef: Measured): Uncertain =
    JavaHelmholtz.waterConductivityEnhanced(t, rho, cp, cv, viscosity, drhoDp, drhoDpRef)

/**
 * Propagate uncertainty of water_conductivity_enhanced through the C export on arrays.
 *
 * C function: `rm_helmholtz_water_conductivity_enhanced_propagate`.
 *
 * @param value input values, in the order t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun waterConductivityEnhancedPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.waterConductivityEnhancedPropagate(value, stdDev, correlation)

/**
 * Measured form of melting_pressure: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_melting_pressure_propagate`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingPressure(ice: Int, t: Measured): Uncertain =
    JavaHelmholtz.meltingPressure(ice, t)

/**
 * Propagate uncertainty of melting_pressure through the C export on arrays.
 *
 * C function: `rm_helmholtz_melting_pressure_propagate`.
 *
 * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun meltingPressurePropagate(ice: Int, value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.meltingPressurePropagate(ice, value, stdDev, correlation)

/**
 * Measured form of sublimation_pressure: one Measured argument per numeric input, in plain-call order.
 *
 * C function: `rm_helmholtz_sublimation_pressure_propagate`.
 *
 * @param t measured input t
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun sublimationPressure(t: Measured): Uncertain =
    JavaHelmholtz.sublimationPressure(t)

/**
 * Propagate uncertainty of sublimation_pressure through the C export on arrays.
 *
 * C function: `rm_helmholtz_sublimation_pressure_propagate`.
 *
 * @param value input values, in the order t
 * @param stdDev input standard deviations
 * @param correlation n by n correlation matrix, or null for identity
 * @return value, standard deviation, gradient and warnings
 * @throws HelmholtzException when the library rejects the call
 */
fun sublimationPressurePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain =
    JavaHelmholtz.sublimationPressurePropagate(value, stdDev, correlation)
