// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Types")

package com.ricemath.helmholtz.kotlin

/** A measured input: a value with its standard deviation. */
typealias Measured = com.ricemath.helmholtz.Measured

/** One result with a standard deviation: value, gradient and warnings. */
typealias Uncertain = com.ricemath.helmholtz.Uncertain

/** The error that a rejected call throws. Read kind(), field() and reason(). */
typealias HelmholtzException = com.ricemath.helmholtz.HelmholtzException

/** The kind of a [HelmholtzException]. */
typealias ErrorKind = com.ricemath.helmholtz.HelmholtzException.Kind

/**
 * Make a measured input.
 * @param value the measured value
 * @param stdDev the standard deviation, zero or more
 * @return the input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/** C value rm_helmholtz_ideal_power. */
typealias IdealPower = com.ricemath.helmholtz.Helmholtz.IdealPower

/** C value rm_helmholtz_ideal_power_f32. */
typealias IdealPowerF32 = com.ricemath.helmholtz.Helmholtz.IdealPowerF32

/** C value rm_helmholtz_planck_einstein. */
typealias PlanckEinstein = com.ricemath.helmholtz.Helmholtz.PlanckEinstein

/** C value rm_helmholtz_planck_einstein_f32. */
typealias PlanckEinsteinF32 = com.ricemath.helmholtz.Helmholtz.PlanckEinsteinF32

/** C value rm_helmholtz_power_term. */
typealias PowerTerm = com.ricemath.helmholtz.Helmholtz.PowerTerm

/** C value rm_helmholtz_power_term_f32. */
typealias PowerTermF32 = com.ricemath.helmholtz.Helmholtz.PowerTermF32

/** C value rm_helmholtz_gauss_term. */
typealias GaussTerm = com.ricemath.helmholtz.Helmholtz.GaussTerm

/** C value rm_helmholtz_gauss_term_f32. */
typealias GaussTermF32 = com.ricemath.helmholtz.Helmholtz.GaussTermF32

/** C value rm_helmholtz_nonanalytic_term. */
typealias NonanalyticTerm = com.ricemath.helmholtz.Helmholtz.NonanalyticTerm

/** C value rm_helmholtz_nonanalytic_term_f32. */
typealias NonanalyticTermF32 = com.ricemath.helmholtz.Helmholtz.NonanalyticTermF32

/** C value rm_helmholtz_ideal. */
typealias Ideal = com.ricemath.helmholtz.Helmholtz.Ideal

/** C value rm_helmholtz_ideal_f32. */
typealias IdealF32 = com.ricemath.helmholtz.Helmholtz.IdealF32

/** C value rm_helmholtz_residual. */
typealias Residual = com.ricemath.helmholtz.Helmholtz.Residual

/** C value rm_helmholtz_residual_f32. */
typealias ResidualF32 = com.ricemath.helmholtz.Helmholtz.ResidualF32

/** C value rm_helmholtz_derivs. */
typealias Derivs = com.ricemath.helmholtz.Helmholtz.Derivs

/** C value rm_helmholtz_derivs_f32. */
typealias DerivsF32 = com.ricemath.helmholtz.Helmholtz.DerivsF32

/** C value rm_helmholtz_ancillary_term. */
typealias AncillaryTerm = com.ricemath.helmholtz.Helmholtz.AncillaryTerm

/** C value rm_helmholtz_ancillary_term_f32. */
typealias AncillaryTermF32 = com.ricemath.helmholtz.Helmholtz.AncillaryTermF32

/** C value rm_helmholtz_fluid. */
typealias Fluid = com.ricemath.helmholtz.Helmholtz.Fluid

/** C value rm_helmholtz_fluid_f32. */
typealias FluidF32 = com.ricemath.helmholtz.Helmholtz.FluidF32

/** C value rm_helmholtz_state_values. */
typealias StateValues = com.ricemath.helmholtz.Helmholtz.StateValues

/** C value rm_helmholtz_state_values_f32. */
typealias StateValuesF32 = com.ricemath.helmholtz.Helmholtz.StateValuesF32

/** C value rm_helmholtz_saturation_values. */
typealias SaturationValues = com.ricemath.helmholtz.Helmholtz.SaturationValues

/** C value rm_helmholtz_saturation_values_f32. */
typealias SaturationValuesF32 = com.ricemath.helmholtz.Helmholtz.SaturationValuesF32

/** C value rm_helmholtz_saturation_p_values. */
typealias SaturationPValues = com.ricemath.helmholtz.Helmholtz.SaturationPValues

/** C value rm_helmholtz_saturation_p_values_f32. */
typealias SaturationPValuesF32 = com.ricemath.helmholtz.Helmholtz.SaturationPValuesF32

/** C value rm_helmholtz_flash_values. */
typealias FlashValues = com.ricemath.helmholtz.Helmholtz.FlashValues

/** C value rm_helmholtz_flash_values_f32. */
typealias FlashValuesF32 = com.ricemath.helmholtz.Helmholtz.FlashValuesF32

/** C value rm_helmholtz_state_derived_values. */
typealias StateDerivedValues = com.ricemath.helmholtz.Helmholtz.StateDerivedValues

/** C value rm_helmholtz_state_derived_values_f32. */
typealias StateDerivedValuesF32 = com.ricemath.helmholtz.Helmholtz.StateDerivedValuesF32

/** C value rm_helmholtz_vaporization_values. */
typealias VaporizationValues = com.ricemath.helmholtz.Helmholtz.VaporizationValues

/** C value rm_helmholtz_vaporization_values_f32. */
typealias VaporizationValuesF32 = com.ricemath.helmholtz.Helmholtz.VaporizationValuesF32

/** C value rm_helmholtz_saturation_slopes_values. */
typealias SaturationSlopesValues = com.ricemath.helmholtz.Helmholtz.SaturationSlopesValues

/** C value rm_helmholtz_saturation_slopes_values_f32. */
typealias SaturationSlopesValuesF32 = com.ricemath.helmholtz.Helmholtz.SaturationSlopesValuesF32

/** C value rm_helmholtz_px_flash. */
typealias PxFlash = com.ricemath.helmholtz.Helmholtz.PxFlash

/** C value rm_helmholtz_px_flash_f32. */
typealias PxFlashF32 = com.ricemath.helmholtz.Helmholtz.PxFlashF32

/** C value rm_helmholtz_quality_flash. */
typealias QualityFlash = com.ricemath.helmholtz.Helmholtz.QualityFlash

/** C value rm_helmholtz_quality_flash_f32. */
typealias QualityFlashF32 = com.ricemath.helmholtz.Helmholtz.QualityFlashF32

/** C value rm_helmholtz_density_flash. */
typealias DensityFlash = com.ricemath.helmholtz.Helmholtz.DensityFlash

/** C value rm_helmholtz_density_flash_f32. */
typealias DensityFlashF32 = com.ricemath.helmholtz.Helmholtz.DensityFlashF32

/** C value rm_helmholtz_double_exp_term. */
typealias DoubleExpTerm = com.ricemath.helmholtz.Helmholtz.DoubleExpTerm

/** C value rm_helmholtz_double_exp_term_f32. */
typealias DoubleExpTermF32 = com.ricemath.helmholtz.Helmholtz.DoubleExpTermF32

/** C value rm_helmholtz_spinodal. */
typealias Spinodal = com.ricemath.helmholtz.Helmholtz.Spinodal

/** C value rm_helmholtz_spinodal_f32. */
typealias SpinodalF32 = com.ricemath.helmholtz.Helmholtz.SpinodalF32

/** C value rm_helmholtz_critical_point_values. */
typealias CriticalPointValues = com.ricemath.helmholtz.Helmholtz.CriticalPointValues

/** C value rm_helmholtz_critical_point_values_f32. */
typealias CriticalPointValuesF32 = com.ricemath.helmholtz.Helmholtz.CriticalPointValuesF32

/** C value rm_helmholtz_gerg_term. */
typealias GergTerm = com.ricemath.helmholtz.Helmholtz.GergTerm

/** C value rm_helmholtz_gerg_term_f32. */
typealias GergTermF32 = com.ricemath.helmholtz.Helmholtz.GergTermF32

/** C value rm_helmholtz_pure_critical. */
typealias PureCritical = com.ricemath.helmholtz.Helmholtz.PureCritical

/** C value rm_helmholtz_pure_critical_f32. */
typealias PureCriticalF32 = com.ricemath.helmholtz.Helmholtz.PureCriticalF32

/** C value rm_helmholtz_gerg_pair. */
typealias GergPair = com.ricemath.helmholtz.Helmholtz.GergPair

/** C value rm_helmholtz_gerg_pair_f32. */
typealias GergPairF32 = com.ricemath.helmholtz.Helmholtz.GergPairF32

/** C value rm_helmholtz_lj_pair. */
typealias LjPair = com.ricemath.helmholtz.Helmholtz.LjPair

/** C value rm_helmholtz_lj_pair_f32. */
typealias LjPairF32 = com.ricemath.helmholtz.Helmholtz.LjPairF32

/** C value rm_helmholtz_reducing. */
typealias Reducing = com.ricemath.helmholtz.Helmholtz.Reducing

/** C value rm_helmholtz_reducing_f32. */
typealias ReducingF32 = com.ricemath.helmholtz.Helmholtz.ReducingF32

/** C value rm_helmholtz_component. */
typealias Component = com.ricemath.helmholtz.Helmholtz.Component

/** C value rm_helmholtz_component_f32. */
typealias ComponentF32 = com.ricemath.helmholtz.Helmholtz.ComponentF32

/** C value rm_helmholtz_departure_pair. */
typealias DeparturePair = com.ricemath.helmholtz.Helmholtz.DeparturePair

/** C value rm_helmholtz_departure_pair_f32. */
typealias DeparturePairF32 = com.ricemath.helmholtz.Helmholtz.DeparturePairF32

/** C value rm_helmholtz_mixture_values. */
typealias MixtureValues = com.ricemath.helmholtz.Helmholtz.MixtureValues

/** C value rm_helmholtz_mixture_values_f32. */
typealias MixtureValuesF32 = com.ricemath.helmholtz.Helmholtz.MixtureValuesF32

/** Water input or result. */
typealias WaterConductivityCritical = com.ricemath.helmholtz.Helmholtz.WaterConductivityCritical

/** Water input or result. */
typealias MeltingRangeValues = com.ricemath.helmholtz.Helmholtz.MeltingRangeValues

/** Water input or result. */
typealias WaterConductivityCriticalF32 = com.ricemath.helmholtz.Helmholtz.WaterConductivityCriticalF32

/** Water input or result. */
typealias MeltingRangeValuesF32 = com.ricemath.helmholtz.Helmholtz.MeltingRangeValuesF32
