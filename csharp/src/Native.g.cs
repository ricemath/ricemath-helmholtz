// Written from capi/include/ricemath_helmholtz.h.
#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_helmholtz_capi";

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_alpha0(RawIdeal* ideal, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_alpha0_f32(RawIdealF32* ideal, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_alphar(RawResidual* residual, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_alphar_f32(RawResidualF32* residual, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_power_terms(RawPowerTerm* terms, nuint termsLen, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_power_terms_f32(RawPowerTermF32* terms, nuint termsLen, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_gauss_terms(RawGaussTerm* terms, nuint termsLen, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_gauss_terms_f32(RawGaussTermF32* terms, nuint termsLen, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_nonanalytic_terms(RawNonanalyticTerm* terms, nuint termsLen, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_nonanalytic_terms_f32(RawNonanalyticTermF32* terms, nuint termsLen, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double pCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_state(RawFluid* fluid, double t, double rho, RawStateValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_density_pt(RawFluid* fluid, double p, double t, int phase, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_pt(RawFluid* fluid, double p, double t, RawFlashValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t(RawFluid* fluid, double t, double rhoL0, double vaporStart, RawSaturationValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_p(RawFluid* fluid, double p, double t0, double rhoL0, double vaporStart, RawSaturationPValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_b(RawFluid* fluid, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_c(RawFluid* fluid, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_boyle_temperature(RawFluid* fluid, double tLo, double tHi, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float pCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float rhoCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float rhoCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_state_f32(RawFluidF32* fluid, float t, float rho, RawStateValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_density_pt_f32(RawFluidF32* fluid, float p, float t, int phase, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_pt_f32(RawFluidF32* fluid, float p, float t, RawFlashValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t_f32(RawFluidF32* fluid, float t, float rhoL0, float vaporStart, RawSaturationValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_p_f32(RawFluidF32* fluid, float p, float t0, float rhoL0, float vaporStart, RawSaturationPValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_b_f32(RawFluidF32* fluid, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_c_f32(RawFluidF32* fluid, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_boyle_temperature_f32(RawFluidF32* fluid, float tLo, float tHi, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity(double t, double rho, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity_enhanced(double t, double rho, double drhoDp, double drhoDpRef, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity(double t, double rho, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity_enhanced(double t, double rho, RawWaterConductivityCritical* critical, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_melting_pressure(int ice, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_melting_range(int ice, RawMeltingRangeValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_sublimation_pressure(double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity_f32(float t, float rho, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_viscosity_enhanced_f32(float t, float rho, float drhoDp, float drhoDpRef, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity_f32(float t, float rho, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_water_conductivity_enhanced_f32(float t, float rho, RawWaterConductivityCriticalF32* critical, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_melting_pressure_f32(int ice, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_melting_range_f32(int ice, RawMeltingRangeValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_sublimation_pressure_f32(float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension_dt(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure_dt(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double pCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density_dt(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density_dt(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double rhoCrit, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_temperature(RawAncillaryTerm* terms, nuint termsLen, double tCrit, double pCrit, double tMin, double p, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_sinh_cosh_terms(RawPlanckEinstein* sinh, nuint sinhLen, RawPlanckEinstein* cosh, nuint coshLen, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_double_exp_terms(RawDoubleExpTerm* terms, nuint termsLen, double delta, double tau, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_spinodal_densities(RawFluid* fluid, double t, RawSpinodal* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_p_from_ancillary(RawFluid* fluid, RawAncillaryTerm* pressure, nuint pressureLen, RawAncillaryTerm* liquid, nuint liquidLen, RawAncillaryTerm* vapor, nuint vaporLen, double tMin, double p, RawSaturationPValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_surface_tension_dt_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_pressure_dt_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float pCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_liquid_density_dt_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float rhoCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_vapor_density_dt_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float rhoCrit, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_ancillary_temperature_f32(RawAncillaryTermF32* terms, nuint termsLen, float tCrit, float pCrit, float tMin, float p, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_sinh_cosh_terms_f32(RawPlanckEinsteinF32* sinh, nuint sinhLen, RawPlanckEinsteinF32* cosh, nuint coshLen, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_double_exp_terms_f32(RawDoubleExpTermF32* terms, nuint termsLen, float delta, float tau, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_spinodal_densities_f32(RawFluidF32* fluid, float t, RawSpinodalF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_p_from_ancillary_f32(RawFluidF32* fluid, RawAncillaryTermF32* pressure, nuint pressureLen, RawAncillaryTermF32* liquid, nuint liquidLen, RawAncillaryTermF32* vapor, nuint vaporLen, float tMin, float p, RawSaturationPValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_critical_point(RawFluid* fluid, double t0, double rho0, RawCriticalPointValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t_from_ancillary(RawFluid* fluid, RawAncillaryTerm* liquid, nuint liquidLen, RawAncillaryTerm* vapor, nuint vaporLen, double t, RawSaturationValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t_from_spinodal(RawFluid* fluid, double t, RawSaturationValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_critical_point_f32(RawFluidF32* fluid, float t0, float rho0, RawCriticalPointValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t_from_ancillary_f32(RawFluidF32* fluid, RawAncillaryTermF32* liquid, nuint liquidLen, RawAncillaryTermF32* vapor, nuint vaporLen, float t, RawSaturationValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_t_from_spinodal_f32(RawFluidF32* fluid, float t, RawSaturationValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_state_derived(RawFluid* fluid, double t, double rho, RawStateDerivedValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_vaporization(RawFluid* fluid, double t, double rhoL0, double rhoV0, RawVaporizationValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_slopes(RawFluid* fluid, double t, double liquid0, double vapor0, RawSaturationSlopesValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_ph(RawFluid* fluid, double p, double h, double tLo, double tHi, RawPxFlash* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_ps(RawFluid* fluid, double p, double s, double tLo, double tHi, RawPxFlash* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_tq(RawFluid* fluid, double t, double quality, double rhoL0, double vaporStart, RawQualityFlash* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_pq(RawFluid* fluid, double p, double quality, double t0, double rhoL0, double vaporStart, RawQualityFlash* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_trho(RawFluid* fluid, double t, double rho, double rhoL0, double vaporStart, RawDensityFlash* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_b_dt(RawFluid* fluid, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_joule_thomson_zero_density(RawFluid* fluid, double t, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_joule_thomson_inversion_zero_density(RawFluid* fluid, double tLo, double tHi, double* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_state_derived_f32(RawFluidF32* fluid, float t, float rho, RawStateDerivedValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_vaporization_f32(RawFluidF32* fluid, float t, float rhoL0, float rhoV0, RawVaporizationValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_saturation_slopes_f32(RawFluidF32* fluid, float t, float liquid0, float vapor0, RawSaturationSlopesValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_ph_f32(RawFluidF32* fluid, float p, float h, float tLo, float tHi, RawPxFlashF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_ps_f32(RawFluidF32* fluid, float p, float s, float tLo, float tHi, RawPxFlashF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_tq_f32(RawFluidF32* fluid, float t, float quality, float rhoL0, float vaporStart, RawQualityFlashF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_pq_f32(RawFluidF32* fluid, float p, float quality, float t0, float rhoL0, float vaporStart, RawQualityFlashF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_flash_trho_f32(RawFluidF32* fluid, float t, float rho, float rhoL0, float vaporStart, RawDensityFlashF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_virial_b_dt_f32(RawFluidF32* fluid, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_joule_thomson_zero_density_f32(RawFluidF32* fluid, float t, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_joule_thomson_inversion_zero_density_f32(RawFluidF32* fluid, float tLo, float tHi, float* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_reducing_gerg(double* x, RawPureCritical* pure, nuint n, RawGergPair* pairs, nuint pairsLen, double* dtDx, double* drhoDx, RawReducing* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_reducing_gerg_f32(float* x, RawPureCriticalF32* pure, nuint n, RawGergPairF32* pairs, nuint pairsLen, float* dtDx, float* drhoDx, RawReducingF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_reducing_lj(double* x, RawPureCritical* pure, nuint n, RawLjPair* pairs, nuint pairsLen, double* dtDx, double* drhoDx, RawReducing* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_reducing_lj_f32(float* x, RawPureCriticalF32* pure, nuint n, RawLjPairF32* pairs, nuint pairsLen, float* dtDx, float* drhoDx, RawReducingF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_mixture_alpha(double* x, RawComponent* components, nuint n, RawReducing* reducing, double delta, double tau, double* idealDx, double* residualDx, RawMixtureValues* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_mixture_alpha_f32(float* x, RawComponentF32* components, nuint n, RawReducingF32* reducing, float delta, float tau, float* idealDx, float* residualDx, RawMixtureValuesF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_departure(double* x, nuint n, RawDeparturePair* pairs, nuint pairsLen, double delta, double tau, double* dx, RawDerivs* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_departure_f32(float* x, nuint n, RawDeparturePairF32* pairs, nuint pairsLen, float delta, float tau, float* dx, RawDerivsF32* @out, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_mixture_alpha_departure(double* x, RawComponent* components, nuint n, RawReducing* reducing, double delta, double tau, double* idealDx, double* residualDx, RawMixtureValues* @out, RawDeparturePair* pairs, nuint pairsLen, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static unsafe partial int rm_helmholtz_mixture_alpha_departure_f32(float* x, RawComponentF32* components, nuint n, RawReducingF32* reducing, float delta, float tau, float* idealDx, float* residualDx, RawMixtureValuesF32* @out, RawDeparturePairF32* pairs, nuint pairsLen, RawErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial nint rm_helmholtz_version();
}
