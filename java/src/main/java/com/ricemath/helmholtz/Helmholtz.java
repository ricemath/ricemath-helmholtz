package com.ricemath.helmholtz;

/** Thermodynamic calculations in molar SI units. All native memory is scoped to one call. */
public final class Helmholtz {
    private Helmholtz() { }
    /** C value rm_helmholtz_ideal_power.
     * @param n n value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     */
    public record IdealPower(double n, double t) { }
    /** C value rm_helmholtz_ideal_power_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     */
    public record IdealPowerF32(float n, float t) { }
    /** C value rm_helmholtz_planck_einstein.
     * @param v v value; molar SI units for dimensional properties
     * @param theta theta value; molar SI units for dimensional properties
     */
    public record PlanckEinstein(double v, double theta) { }
    /** C value rm_helmholtz_planck_einstein_f32.
     * @param v v value; molar SI units for dimensional properties
     * @param theta theta value; molar SI units for dimensional properties
     */
    public record PlanckEinsteinF32(float v, float theta) { }
    /** C value rm_helmholtz_power_term.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param l l value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     */
    public record PowerTerm(double n, int d, double t, int l, double gamma) { }
    /** C value rm_helmholtz_power_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param l l value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     */
    public record PowerTermF32(float n, int d, float t, int l, float gamma) { }
    /** C value rm_helmholtz_gauss_term.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param eta eta value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     * @param epsilon epsilon value; molar SI units for dimensional properties
     */
    public record GaussTerm(double n, int d, double t, double eta, double beta, double gamma, double epsilon) { }
    /** C value rm_helmholtz_gauss_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param eta eta value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     * @param epsilon epsilon value; molar SI units for dimensional properties
     */
    public record GaussTermF32(float n, int d, float t, float eta, float beta, float gamma, float epsilon) { }
    /** C value rm_helmholtz_nonanalytic_term.
     * @param n n value; molar SI units for dimensional properties
     * @param a a value; molar SI units for dimensional properties
     * @param b b value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param bigA bigA value; molar SI units for dimensional properties
     * @param bigB bigB value; molar SI units for dimensional properties
     * @param bigC bigC value; molar SI units for dimensional properties
     * @param bigD bigD value; molar SI units for dimensional properties
     */
    public record NonanalyticTerm(double n, double a, double b, double beta, double bigA, double bigB, double bigC, double bigD) { }
    /** C value rm_helmholtz_nonanalytic_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param a a value; molar SI units for dimensional properties
     * @param b b value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param bigA bigA value; molar SI units for dimensional properties
     * @param bigB bigB value; molar SI units for dimensional properties
     * @param bigC bigC value; molar SI units for dimensional properties
     * @param bigD bigD value; molar SI units for dimensional properties
     */
    public record NonanalyticTermF32(float n, float a, float b, float beta, float bigA, float bigB, float bigC, float bigD) { }
    /** C value rm_helmholtz_ideal.
     * @param a1 a1 value; molar SI units for dimensional properties
     * @param a2 a2 value; molar SI units for dimensional properties
     * @param c c value; molar SI units for dimensional properties
     * @param power power value; molar SI units for dimensional properties
     * @param planck planck value; molar SI units for dimensional properties
     */
    public record Ideal(double a1, double a2, double c, IdealPower[] power, PlanckEinstein[] planck) { }
    /** C value rm_helmholtz_ideal_f32.
     * @param a1 a1 value; molar SI units for dimensional properties
     * @param a2 a2 value; molar SI units for dimensional properties
     * @param c c value; molar SI units for dimensional properties
     * @param power power value; molar SI units for dimensional properties
     * @param planck planck value; molar SI units for dimensional properties
     */
    public record IdealF32(float a1, float a2, float c, IdealPowerF32[] power, PlanckEinsteinF32[] planck) { }
    /** C value rm_helmholtz_residual.
     * @param power power value; molar SI units for dimensional properties
     * @param gauss gauss value; molar SI units for dimensional properties
     * @param nonanalytic nonanalytic value; molar SI units for dimensional properties
     */
    public record Residual(PowerTerm[] power, GaussTerm[] gauss, NonanalyticTerm[] nonanalytic) { }
    /** C value rm_helmholtz_residual_f32.
     * @param power power value; molar SI units for dimensional properties
     * @param gauss gauss value; molar SI units for dimensional properties
     * @param nonanalytic nonanalytic value; molar SI units for dimensional properties
     */
    public record ResidualF32(PowerTermF32[] power, GaussTermF32[] gauss, NonanalyticTermF32[] nonanalytic) { }
    /** C value rm_helmholtz_derivs.
     * @param a a value; molar SI units for dimensional properties
     * @param aD aD value; molar SI units for dimensional properties
     * @param aT aT value; molar SI units for dimensional properties
     * @param aDd aDd value; molar SI units for dimensional properties
     * @param aDt aDt value; molar SI units for dimensional properties
     * @param aTt aTt value; molar SI units for dimensional properties
     */
    public record Derivs(double a, double aD, double aT, double aDd, double aDt, double aTt) { }
    /** C value rm_helmholtz_derivs_f32.
     * @param a a value; molar SI units for dimensional properties
     * @param aD aD value; molar SI units for dimensional properties
     * @param aT aT value; molar SI units for dimensional properties
     * @param aDd aDd value; molar SI units for dimensional properties
     * @param aDt aDt value; molar SI units for dimensional properties
     * @param aTt aTt value; molar SI units for dimensional properties
     */
    public record DerivsF32(float a, float aD, float aT, float aDd, float aDt, float aTt) { }
    /** C value rm_helmholtz_ancillary_term.
     * @param n n value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     */
    public record AncillaryTerm(double n, double t) { }
    /** C value rm_helmholtz_ancillary_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     */
    public record AncillaryTermF32(float n, float t) { }
    /** C value rm_helmholtz_fluid.
     * @param tRed tRed value; molar SI units for dimensional properties
     * @param rhoRed rhoRed value; molar SI units for dimensional properties
     * @param r r value; molar SI units for dimensional properties
     * @param molarMass molarMass value; molar SI units for dimensional properties
     * @param tCrit tCrit value; molar SI units for dimensional properties
     * @param pCrit pCrit value; molar SI units for dimensional properties
     * @param rhoCrit rhoCrit value; molar SI units for dimensional properties
     * @param rhoMax rhoMax value; molar SI units for dimensional properties
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record Fluid(double tRed, double rhoRed, double r, double molarMass, double tCrit, double pCrit, double rhoCrit, double rhoMax, Ideal ideal, Residual residual) { }
    /** C value rm_helmholtz_fluid_f32.
     * @param tRed tRed value; molar SI units for dimensional properties
     * @param rhoRed rhoRed value; molar SI units for dimensional properties
     * @param r r value; molar SI units for dimensional properties
     * @param molarMass molarMass value; molar SI units for dimensional properties
     * @param tCrit tCrit value; molar SI units for dimensional properties
     * @param pCrit pCrit value; molar SI units for dimensional properties
     * @param rhoCrit rhoCrit value; molar SI units for dimensional properties
     * @param rhoMax rhoMax value; molar SI units for dimensional properties
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record FluidF32(float tRed, float rhoRed, float r, float molarMass, float tCrit, float pCrit, float rhoCrit, float rhoMax, IdealF32 ideal, ResidualF32 residual) { }
    /** C value rm_helmholtz_state_values.
     * @param p p value; molar SI units for dimensional properties
     * @param z z value; molar SI units for dimensional properties
     * @param u u value; molar SI units for dimensional properties
     * @param h h value; molar SI units for dimensional properties
     * @param s s value; molar SI units for dimensional properties
     * @param a a value; molar SI units for dimensional properties
     * @param g g value; molar SI units for dimensional properties
     * @param cv cv value; molar SI units for dimensional properties
     * @param cp cp value; molar SI units for dimensional properties
     * @param w w value; molar SI units for dimensional properties
     * @param dpDrho dpDrho value; molar SI units for dimensional properties
     * @param dpDt dpDt value; molar SI units for dimensional properties
     * @param lnPhi lnPhi value; molar SI units for dimensional properties
     */
    public record StateValues(double p, double z, double u, double h, double s, double a, double g, double cv, double cp, double w, double dpDrho, double dpDt, double lnPhi) { }
    /** C value rm_helmholtz_state_values_f32.
     * @param p p value; molar SI units for dimensional properties
     * @param z z value; molar SI units for dimensional properties
     * @param u u value; molar SI units for dimensional properties
     * @param h h value; molar SI units for dimensional properties
     * @param s s value; molar SI units for dimensional properties
     * @param a a value; molar SI units for dimensional properties
     * @param g g value; molar SI units for dimensional properties
     * @param cv cv value; molar SI units for dimensional properties
     * @param cp cp value; molar SI units for dimensional properties
     * @param w w value; molar SI units for dimensional properties
     * @param dpDrho dpDrho value; molar SI units for dimensional properties
     * @param dpDt dpDt value; molar SI units for dimensional properties
     * @param lnPhi lnPhi value; molar SI units for dimensional properties
     */
    public record StateValuesF32(float p, float z, float u, float h, float s, float a, float g, float cv, float cp, float w, float dpDrho, float dpDt, float lnPhi) { }
    /** C value rm_helmholtz_saturation_values.
     * @param p p value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record SaturationValues(double p, double rhoL, double rhoV, int iterations) { }
    /** C value rm_helmholtz_saturation_values_f32.
     * @param p p value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record SaturationValuesF32(float p, float rhoL, float rhoV, int iterations) { }
    /** C value rm_helmholtz_saturation_p_values.
     * @param t t value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record SaturationPValues(double t, double rhoL, double rhoV, int iterations) { }
    /** C value rm_helmholtz_saturation_p_values_f32.
     * @param t t value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record SaturationPValuesF32(float t, float rhoL, float rhoV, int iterations) { }
    /** C value rm_helmholtz_flash_values.
     * @param phase phase value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param state state value; molar SI units for dimensional properties
     */
    public record FlashValues(int phase, double rho, StateValues state) { }
    /** C value rm_helmholtz_flash_values_f32.
     * @param phase phase value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param state state value; molar SI units for dimensional properties
     */
    public record FlashValuesF32(int phase, float rho, StateValuesF32 state) { }
    /** C value rm_helmholtz_state_derived_values.
     * @param kappaT kappaT value; molar SI units for dimensional properties
     * @param alphaP alphaP value; molar SI units for dimensional properties
     * @param muJt muJt value; molar SI units for dimensional properties
     * @param kappaS kappaS value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     * @param kappaIsentropic kappaIsentropic value; molar SI units for dimensional properties
     */
    public record StateDerivedValues(double kappaT, double alphaP, double muJt, double kappaS, double gamma, double kappaIsentropic) { }
    /** C value rm_helmholtz_state_derived_values_f32.
     * @param kappaT kappaT value; molar SI units for dimensional properties
     * @param alphaP alphaP value; molar SI units for dimensional properties
     * @param muJt muJt value; molar SI units for dimensional properties
     * @param kappaS kappaS value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     * @param kappaIsentropic kappaIsentropic value; molar SI units for dimensional properties
     */
    public record StateDerivedValuesF32(float kappaT, float alphaP, float muJt, float kappaS, float gamma, float kappaIsentropic) { }
    /** C value rm_helmholtz_vaporization_values.
     * @param sat sat value; molar SI units for dimensional properties
     * @param dh dh value; molar SI units for dimensional properties
     * @param ds ds value; molar SI units for dimensional properties
     * @param dpDt dpDt value; molar SI units for dimensional properties
     */
    public record VaporizationValues(SaturationValues sat, double dh, double ds, double dpDt) { }
    /** C value rm_helmholtz_vaporization_values_f32.
     * @param sat sat value; molar SI units for dimensional properties
     * @param dh dh value; molar SI units for dimensional properties
     * @param ds ds value; molar SI units for dimensional properties
     * @param dpDt dpDt value; molar SI units for dimensional properties
     */
    public record VaporizationValuesF32(SaturationValuesF32 sat, float dh, float ds, float dpDt) { }
    /** C value rm_helmholtz_saturation_slopes_values.
     * @param vap vap value; molar SI units for dimensional properties
     * @param drhoLDt drhoLDt value; molar SI units for dimensional properties
     * @param drhoVDt drhoVDt value; molar SI units for dimensional properties
     * @param dhLDt dhLDt value; molar SI units for dimensional properties
     * @param dhVDt dhVDt value; molar SI units for dimensional properties
     * @param cSatL cSatL value; molar SI units for dimensional properties
     * @param cSatV cSatV value; molar SI units for dimensional properties
     */
    public record SaturationSlopesValues(VaporizationValues vap, double drhoLDt, double drhoVDt, double dhLDt, double dhVDt, double cSatL, double cSatV) { }
    /** C value rm_helmholtz_saturation_slopes_values_f32.
     * @param vap vap value; molar SI units for dimensional properties
     * @param drhoLDt drhoLDt value; molar SI units for dimensional properties
     * @param drhoVDt drhoVDt value; molar SI units for dimensional properties
     * @param dhLDt dhLDt value; molar SI units for dimensional properties
     * @param dhVDt dhVDt value; molar SI units for dimensional properties
     * @param cSatL cSatL value; molar SI units for dimensional properties
     * @param cSatV cSatV value; molar SI units for dimensional properties
     */
    public record SaturationSlopesValuesF32(VaporizationValuesF32 vap, float drhoLDt, float drhoVDt, float dhLDt, float dhVDt, float cSatL, float cSatV) { }
    /** C value rm_helmholtz_px_flash.
     * @param t t value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param quality quality value; molar SI units for dimensional properties
     */
    public record PxFlash(double t, double rho, double quality) { }
    /** C value rm_helmholtz_px_flash_f32.
     * @param t t value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param quality quality value; molar SI units for dimensional properties
     */
    public record PxFlashF32(float t, float rho, float quality) { }
    /** C value rm_helmholtz_quality_flash.
     * @param t t value; molar SI units for dimensional properties
     * @param p p value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param u u value; molar SI units for dimensional properties
     * @param h h value; molar SI units for dimensional properties
     * @param s s value; molar SI units for dimensional properties
     */
    public record QualityFlash(double t, double p, double rhoL, double rhoV, double rho, double u, double h, double s) { }
    /** C value rm_helmholtz_quality_flash_f32.
     * @param t t value; molar SI units for dimensional properties
     * @param p p value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param u u value; molar SI units for dimensional properties
     * @param h h value; molar SI units for dimensional properties
     * @param s s value; molar SI units for dimensional properties
     */
    public record QualityFlashF32(float t, float p, float rhoL, float rhoV, float rho, float u, float h, float s) { }
    /** C value rm_helmholtz_density_flash.
     * @param phase phase value; molar SI units for dimensional properties
     * @param quality quality value; molar SI units for dimensional properties
     * @param state state value; molar SI units for dimensional properties
     * @param flash flash value; molar SI units for dimensional properties
     */
    public record DensityFlash(int phase, double quality, StateValues state, QualityFlash flash) { }
    /** C value rm_helmholtz_density_flash_f32.
     * @param phase phase value; molar SI units for dimensional properties
     * @param quality quality value; molar SI units for dimensional properties
     * @param state state value; molar SI units for dimensional properties
     * @param flash flash value; molar SI units for dimensional properties
     */
    public record DensityFlashF32(int phase, float quality, StateValuesF32 state, QualityFlashF32 flash) { }
    /** C value rm_helmholtz_double_exp_term.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param ld ld value; molar SI units for dimensional properties
     * @param gd gd value; molar SI units for dimensional properties
     * @param lt lt value; molar SI units for dimensional properties
     * @param gt gt value; molar SI units for dimensional properties
     */
    public record DoubleExpTerm(double n, int d, double t, int ld, double gd, int lt, double gt) { }
    /** C value rm_helmholtz_double_exp_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param ld ld value; molar SI units for dimensional properties
     * @param gd gd value; molar SI units for dimensional properties
     * @param lt lt value; molar SI units for dimensional properties
     * @param gt gt value; molar SI units for dimensional properties
     */
    public record DoubleExpTermF32(float n, int d, float t, int ld, float gd, int lt, float gt) { }
    /** C value rm_helmholtz_spinodal.
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     */
    public record Spinodal(double rhoV, double rhoL) { }
    /** C value rm_helmholtz_spinodal_f32.
     * @param rhoV rhoV value; molar SI units for dimensional properties
     * @param rhoL rhoL value; molar SI units for dimensional properties
     */
    public record SpinodalF32(float rhoV, float rhoL) { }
    /** C value rm_helmholtz_critical_point_values.
     * @param t t value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param p p value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record CriticalPointValues(double t, double rho, double p, int iterations) { }
    /** C value rm_helmholtz_critical_point_values_f32.
     * @param t t value; molar SI units for dimensional properties
     * @param rho rho value; molar SI units for dimensional properties
     * @param p p value; molar SI units for dimensional properties
     * @param iterations iterations value; molar SI units for dimensional properties
     */
    public record CriticalPointValuesF32(float t, float rho, float p, int iterations) { }
    /** C value rm_helmholtz_gerg_term.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param eta eta value; molar SI units for dimensional properties
     * @param epsilon epsilon value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     */
    public record GergTerm(double n, int d, double t, double eta, double epsilon, double beta, double gamma) { }
    /** C value rm_helmholtz_gerg_term_f32.
     * @param n n value; molar SI units for dimensional properties
     * @param d d value; molar SI units for dimensional properties
     * @param t t value; molar SI units for dimensional properties
     * @param eta eta value; molar SI units for dimensional properties
     * @param epsilon epsilon value; molar SI units for dimensional properties
     * @param beta beta value; molar SI units for dimensional properties
     * @param gamma gamma value; molar SI units for dimensional properties
     */
    public record GergTermF32(float n, int d, float t, float eta, float epsilon, float beta, float gamma) { }
    /** C value rm_helmholtz_pure_critical.
     * @param tC tC value; molar SI units for dimensional properties
     * @param rhoC rhoC value; molar SI units for dimensional properties
     */
    public record PureCritical(double tC, double rhoC) { }
    /** C value rm_helmholtz_pure_critical_f32.
     * @param tC tC value; molar SI units for dimensional properties
     * @param rhoC rhoC value; molar SI units for dimensional properties
     */
    public record PureCriticalF32(float tC, float rhoC) { }
    /** C value rm_helmholtz_gerg_pair.
     * @param betaT betaT value; molar SI units for dimensional properties
     * @param gammaT gammaT value; molar SI units for dimensional properties
     * @param betaV betaV value; molar SI units for dimensional properties
     * @param gammaV gammaV value; molar SI units for dimensional properties
     */
    public record GergPair(double betaT, double gammaT, double betaV, double gammaV) { }
    /** C value rm_helmholtz_gerg_pair_f32.
     * @param betaT betaT value; molar SI units for dimensional properties
     * @param gammaT gammaT value; molar SI units for dimensional properties
     * @param betaV betaV value; molar SI units for dimensional properties
     * @param gammaV gammaV value; molar SI units for dimensional properties
     */
    public record GergPairF32(float betaT, float gammaT, float betaV, float gammaV) { }
    /** C value rm_helmholtz_lj_pair.
     * @param zetaT zetaT value; molar SI units for dimensional properties
     * @param zetaV zetaV value; molar SI units for dimensional properties
     */
    public record LjPair(double zetaT, double zetaV) { }
    /** C value rm_helmholtz_lj_pair_f32.
     * @param zetaT zetaT value; molar SI units for dimensional properties
     * @param zetaV zetaV value; molar SI units for dimensional properties
     */
    public record LjPairF32(float zetaT, float zetaV) { }
    /** C value rm_helmholtz_reducing.
     * @param tR tR value; molar SI units for dimensional properties
     * @param rhoR rhoR value; molar SI units for dimensional properties
     */
    public record Reducing(double tR, double rhoR) { }
    /** C value rm_helmholtz_reducing_f32.
     * @param tR tR value; molar SI units for dimensional properties
     * @param rhoR rhoR value; molar SI units for dimensional properties
     */
    public record ReducingF32(float tR, float rhoR) { }
    /** C value rm_helmholtz_component.
     * @param critical critical value; molar SI units for dimensional properties
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record Component(PureCritical critical, Ideal ideal, Residual residual) { }
    /** C value rm_helmholtz_component_f32.
     * @param critical critical value; molar SI units for dimensional properties
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record ComponentF32(PureCriticalF32 critical, IdealF32 ideal, ResidualF32 residual) { }
    /** C value rm_helmholtz_departure_pair.
     * @param f f value; molar SI units for dimensional properties
     * @param power power value; molar SI units for dimensional properties
     * @param gerg gerg value; molar SI units for dimensional properties
     */
    public record DeparturePair(double f, PowerTerm[] power, GergTerm[] gerg) { }
    /** C value rm_helmholtz_departure_pair_f32.
     * @param f f value; molar SI units for dimensional properties
     * @param power power value; molar SI units for dimensional properties
     * @param gerg gerg value; molar SI units for dimensional properties
     */
    public record DeparturePairF32(float f, PowerTermF32[] power, GergTermF32[] gerg) { }
    /** C value rm_helmholtz_mixture_values.
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record MixtureValues(Derivs ideal, Derivs residual) { }
    /** C value rm_helmholtz_mixture_values_f32.
     * @param ideal ideal value; molar SI units for dimensional properties
     * @param residual residual value; molar SI units for dimensional properties
     */
    public record MixtureValuesF32(DerivsF32 ideal, DerivsF32 residual) { }
    /** Water input or result.
     * @param cp J/(kg K)
     * @param cv J/(kg K)
     * @param viscosity Pa s
     * @param drhoDp kg/(m3 Pa)
     * @param drhoDpRef kg/(m3 Pa), at 970.644 K
     */
    public record WaterConductivityCritical(double cp, double cv, double viscosity, double drhoDp, double drhoDpRef) { }
    /** Water input or result.
     * @param lo K, lower bound
     * @param hi K, upper bound
     */
    public record MeltingRangeValues(double lo, double hi) { }
    /** Water input or result.
     * @param cp J/(kg K)
     * @param cv J/(kg K)
     * @param viscosity Pa s
     * @param drhoDp kg/(m3 Pa)
     * @param drhoDpRef kg/(m3 Pa), at 970.644 K
     */
    public record WaterConductivityCriticalF32(float cp, float cv, float viscosity, float drhoDp, float drhoDpRef) { }
    /** Water input or result.
     * @param lo K, lower bound
     * @param hi K, upper bound
     */
    public record MeltingRangeValuesF32(float lo, float hi) { }
    static {
        Native.define(WaterConductivityCritical.class, "double cp;double cv;double viscosity;double drho_dp;double drho_dp_ref");
        Native.define(MeltingRangeValues.class, "double lo;double hi");
        Native.define(WaterConductivityCriticalF32.class, "float cp;float cv;float viscosity;float drho_dp;float drho_dp_ref");
        Native.define(MeltingRangeValuesF32.class, "float lo;float hi");

        Native.define(IdealPower.class, "double n;double t");
        Native.define(IdealPowerF32.class, "float n;float t");
        Native.define(PlanckEinstein.class, "double v;double theta");
        Native.define(PlanckEinsteinF32.class, "float v;float theta");
        Native.define(PowerTerm.class, "double n;uint32_t d;double t;uint32_t l;double gamma");
        Native.define(PowerTermF32.class, "float n;uint32_t d;float t;uint32_t l;float gamma");
        Native.define(GaussTerm.class, "double n;uint32_t d;double t;double eta;double beta;double gamma;double epsilon");
        Native.define(GaussTermF32.class, "float n;uint32_t d;float t;float eta;float beta;float gamma;float epsilon");
        Native.define(NonanalyticTerm.class, "double n;double a;double b;double beta;double big_a;double big_b;double big_c;double big_d");
        Native.define(NonanalyticTermF32.class, "float n;float a;float b;float beta;float big_a;float big_b;float big_c;float big_d");
        Native.define(Ideal.class, "double a1;double a2;double c;rm_helmholtz_ideal_power * power;size_t power_len;rm_helmholtz_planck_einstein * planck;size_t planck_len");
        Native.define(IdealF32.class, "float a1;float a2;float c;rm_helmholtz_ideal_power_f32 * power;size_t power_len;rm_helmholtz_planck_einstein_f32 * planck;size_t planck_len");
        Native.define(Residual.class, "rm_helmholtz_power_term * power;size_t power_len;rm_helmholtz_gauss_term * gauss;size_t gauss_len;rm_helmholtz_nonanalytic_term * nonanalytic;size_t nonanalytic_len");
        Native.define(ResidualF32.class, "rm_helmholtz_power_term_f32 * power;size_t power_len;rm_helmholtz_gauss_term_f32 * gauss;size_t gauss_len;rm_helmholtz_nonanalytic_term_f32 * nonanalytic;size_t nonanalytic_len");
        Native.define(Derivs.class, "double a;double a_d;double a_t;double a_dd;double a_dt;double a_tt");
        Native.define(DerivsF32.class, "float a;float a_d;float a_t;float a_dd;float a_dt;float a_tt");
        Native.define(AncillaryTerm.class, "double n;double t");
        Native.define(AncillaryTermF32.class, "float n;float t");
        Native.define(Fluid.class, "double t_red;double rho_red;double r;double molar_mass;double t_crit;double p_crit;double rho_crit;double rho_max;rm_helmholtz_ideal ideal;rm_helmholtz_residual residual");
        Native.define(FluidF32.class, "float t_red;float rho_red;float r;float molar_mass;float t_crit;float p_crit;float rho_crit;float rho_max;rm_helmholtz_ideal_f32 ideal;rm_helmholtz_residual_f32 residual");
        Native.define(StateValues.class, "double p;double z;double u;double h;double s;double a;double g;double cv;double cp;double w;double dp_drho;double dp_dt;double ln_phi");
        Native.define(StateValuesF32.class, "float p;float z;float u;float h;float s;float a;float g;float cv;float cp;float w;float dp_drho;float dp_dt;float ln_phi");
        Native.define(SaturationValues.class, "double p;double rho_l;double rho_v;uint32_t iterations");
        Native.define(SaturationValuesF32.class, "float p;float rho_l;float rho_v;uint32_t iterations");
        Native.define(SaturationPValues.class, "double t;double rho_l;double rho_v;uint32_t iterations");
        Native.define(SaturationPValuesF32.class, "float t;float rho_l;float rho_v;uint32_t iterations");
        Native.define(FlashValues.class, "int32_t phase;double rho;rm_helmholtz_state_values state");
        Native.define(FlashValuesF32.class, "int32_t phase;float rho;rm_helmholtz_state_values_f32 state");
        Native.define(StateDerivedValues.class, "double kappa_t;double alpha_p;double mu_jt;double kappa_s;double gamma;double kappa_isentropic");
        Native.define(StateDerivedValuesF32.class, "float kappa_t;float alpha_p;float mu_jt;float kappa_s;float gamma;float kappa_isentropic");
        Native.define(VaporizationValues.class, "rm_helmholtz_saturation_values sat;double dh;double ds;double dp_dt");
        Native.define(VaporizationValuesF32.class, "rm_helmholtz_saturation_values_f32 sat;float dh;float ds;float dp_dt");
        Native.define(SaturationSlopesValues.class, "rm_helmholtz_vaporization_values vap;double drho_l_dt;double drho_v_dt;double dh_l_dt;double dh_v_dt;double c_sat_l;double c_sat_v");
        Native.define(SaturationSlopesValuesF32.class, "rm_helmholtz_vaporization_values_f32 vap;float drho_l_dt;float drho_v_dt;float dh_l_dt;float dh_v_dt;float c_sat_l;float c_sat_v");
        Native.define(PxFlash.class, "double t;double rho;double quality");
        Native.define(PxFlashF32.class, "float t;float rho;float quality");
        Native.define(QualityFlash.class, "double t;double p;double rho_l;double rho_v;double rho;double u;double h;double s");
        Native.define(QualityFlashF32.class, "float t;float p;float rho_l;float rho_v;float rho;float u;float h;float s");
        Native.define(DensityFlash.class, "int32_t phase;double quality;rm_helmholtz_state_values state;rm_helmholtz_quality_flash flash");
        Native.define(DensityFlashF32.class, "int32_t phase;float quality;rm_helmholtz_state_values_f32 state;rm_helmholtz_quality_flash_f32 flash");
        Native.define(DoubleExpTerm.class, "double n;uint32_t d;double t;uint32_t ld;double gd;uint32_t lt;double gt");
        Native.define(DoubleExpTermF32.class, "float n;uint32_t d;float t;uint32_t ld;float gd;uint32_t lt;float gt");
        Native.define(Spinodal.class, "double rho_v;double rho_l");
        Native.define(SpinodalF32.class, "float rho_v;float rho_l");
        Native.define(CriticalPointValues.class, "double t;double rho;double p;uint32_t iterations");
        Native.define(CriticalPointValuesF32.class, "float t;float rho;float p;uint32_t iterations");
        Native.define(GergTerm.class, "double n;uint32_t d;double t;double eta;double epsilon;double beta;double gamma");
        Native.define(GergTermF32.class, "float n;uint32_t d;float t;float eta;float epsilon;float beta;float gamma");
        Native.define(PureCritical.class, "double t_c;double rho_c");
        Native.define(PureCriticalF32.class, "float t_c;float rho_c");
        Native.define(GergPair.class, "double beta_t;double gamma_t;double beta_v;double gamma_v");
        Native.define(GergPairF32.class, "float beta_t;float gamma_t;float beta_v;float gamma_v");
        Native.define(LjPair.class, "double zeta_t;double zeta_v");
        Native.define(LjPairF32.class, "float zeta_t;float zeta_v");
        Native.define(Reducing.class, "double t_r;double rho_r");
        Native.define(ReducingF32.class, "float t_r;float rho_r");
        Native.define(Component.class, "rm_helmholtz_pure_critical critical;rm_helmholtz_ideal ideal;rm_helmholtz_residual residual");
        Native.define(ComponentF32.class, "rm_helmholtz_pure_critical_f32 critical;rm_helmholtz_ideal_f32 ideal;rm_helmholtz_residual_f32 residual");
        Native.define(DeparturePair.class, "double f;rm_helmholtz_power_term * power;size_t power_len;rm_helmholtz_gerg_term * gerg;size_t gerg_len");
        Native.define(DeparturePairF32.class, "float f;rm_helmholtz_power_term_f32 * power;size_t power_len;rm_helmholtz_gerg_term_f32 * gerg;size_t gerg_len");
        Native.define(MixtureValues.class, "rm_helmholtz_derivs ideal;rm_helmholtz_derivs residual");
        Native.define(MixtureValuesF32.class, "rm_helmholtz_derivs_f32 ideal;rm_helmholtz_derivs_f32 residual");
    }
    /** alpha0.
     * @param ideal ideal input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs alpha0(Ideal ideal, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_alpha0",
            "rm_helmholtz_ideal *;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 3, ideal, delta, tau);
    }
    /** alpha0.
     * @param ideal ideal input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 alpha0(IdealF32 ideal, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_alpha0_f32",
            "rm_helmholtz_ideal_f32 *;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 3, ideal, delta, tau);
    }
    /** alphar.
     * @param residual residual input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs alphar(Residual residual, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_alphar",
            "rm_helmholtz_residual *;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 3, residual, delta, tau);
    }
    /** alphar.
     * @param residual residual input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 alphar(ResidualF32 residual, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_alphar_f32",
            "rm_helmholtz_residual_f32 *;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 3, residual, delta, tau);
    }
    /** power terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs powerTerms(PowerTerm[] terms, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_power_terms",
            "rm_helmholtz_power_term *;size_t;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** power terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 powerTerms(PowerTermF32[] terms, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_power_terms_f32",
            "rm_helmholtz_power_term_f32 *;size_t;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** gauss terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs gaussTerms(GaussTerm[] terms, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_gauss_terms",
            "rm_helmholtz_gauss_term *;size_t;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** gauss terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 gaussTerms(GaussTermF32[] terms, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_gauss_terms_f32",
            "rm_helmholtz_gauss_term_f32 *;size_t;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** nonanalytic terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs nonanalyticTerms(NonanalyticTerm[] terms, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_nonanalytic_terms",
            "rm_helmholtz_nonanalytic_term *;size_t;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** nonanalytic terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 nonanalyticTerms(NonanalyticTermF32[] terms, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_nonanalytic_terms_f32",
            "rm_helmholtz_nonanalytic_term_f32 *;size_t;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** Decode a C error.
     * @param code encoded C error
     * @return error category
     */
    public static HelmholtzException.Kind errorKind(int code) { return Native.kind(code); }
    /** Decode a C error name.
     * @param code encoded C error
     * @return category name
     */
    public static String errorKindName(int code) { return Native.kindName(code); }
    /** Library version.
     * @return native library version
     */
    public static String version() { return Native.version(); }
    /** ancillary pressure.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryPressure(AncillaryTerm[] terms, double tCrit, double pCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_pressure", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary liquid density.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryLiquidDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_liquid_density", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary vapor density.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryVaporDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_vapor_density", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** state.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @return StateValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static StateValues state(Fluid fluid, double t, double rho) {
        return Native.result(StateValues.class, "rm_helmholtz_state",
            "rm_helmholtz_fluid *;double;double;rm_helmholtz_state_values *;rm_helmholtz_error_detail *", 3, fluid, t, rho);
    }
    /** density pt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param phase phase input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double densityPt(Fluid fluid, double p, double t, int phase) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_density_pt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double"), Native.type("int32_t"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, p, t, phase, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** flash pt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return FlashValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static FlashValues flashPt(Fluid fluid, double p, double t) {
        return Native.result(FlashValues.class, "rm_helmholtz_flash_pt",
            "rm_helmholtz_fluid *;double;double;rm_helmholtz_flash_values *;rm_helmholtz_error_detail *", 3, fluid, p, t);
    }
    /** saturation t.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return SaturationValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValues saturationT(Fluid fluid, double t, double rhoL0, double vaporStart) {
        return Native.result(SaturationValues.class, "rm_helmholtz_saturation_t",
            "rm_helmholtz_fluid *;double;double;double;rm_helmholtz_saturation_values *;rm_helmholtz_error_detail *", 4, fluid, t, rhoL0, vaporStart);
    }
    /** saturation p.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return SaturationPValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationPValues saturationP(Fluid fluid, double p, double t0, double rhoL0, double vaporStart) {
        return Native.result(SaturationPValues.class, "rm_helmholtz_saturation_p",
            "rm_helmholtz_fluid *;double;double;double;double;rm_helmholtz_saturation_p_values *;rm_helmholtz_error_detail *", 5, fluid, p, t0, rhoL0, vaporStart);
    }
    /** virial b.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double virialB(Fluid fluid, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_b", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** virial c.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double virialC(Fluid fluid, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_c", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** boyle temperature.
     * @param fluid fluid input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double boyleTemperature(Fluid fluid, double tLo, double tHi) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_boyle_temperature", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, tLo, tHi, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary pressure.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryPressure(AncillaryTermF32[] terms, float tCrit, float pCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_pressure_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary liquid density.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryLiquidDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_liquid_density_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary vapor density.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryVaporDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_vapor_density_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** state.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @return StateValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static StateValuesF32 state(FluidF32 fluid, float t, float rho) {
        return Native.result(StateValuesF32.class, "rm_helmholtz_state_f32",
            "rm_helmholtz_fluid_f32 *;float;float;rm_helmholtz_state_values_f32 *;rm_helmholtz_error_detail *", 3, fluid, t, rho);
    }
    /** density pt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param phase phase input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float densityPt(FluidF32 fluid, float p, float t, int phase) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_density_pt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float"), Native.type("int32_t"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, p, t, phase, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** flash pt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return FlashValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static FlashValuesF32 flashPt(FluidF32 fluid, float p, float t) {
        return Native.result(FlashValuesF32.class, "rm_helmholtz_flash_pt_f32",
            "rm_helmholtz_fluid_f32 *;float;float;rm_helmholtz_flash_values_f32 *;rm_helmholtz_error_detail *", 3, fluid, p, t);
    }
    /** saturation t.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return SaturationValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValuesF32 saturationT(FluidF32 fluid, float t, float rhoL0, float vaporStart) {
        return Native.result(SaturationValuesF32.class, "rm_helmholtz_saturation_t_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;rm_helmholtz_saturation_values_f32 *;rm_helmholtz_error_detail *", 4, fluid, t, rhoL0, vaporStart);
    }
    /** saturation p.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return SaturationPValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationPValuesF32 saturationP(FluidF32 fluid, float p, float t0, float rhoL0, float vaporStart) {
        return Native.result(SaturationPValuesF32.class, "rm_helmholtz_saturation_p_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;rm_helmholtz_saturation_p_values_f32 *;rm_helmholtz_error_detail *", 5, fluid, p, t0, rhoL0, vaporStart);
    }
    /** virial b.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float virialB(FluidF32 fluid, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_b_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** virial c.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float virialC(FluidF32 fluid, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_c_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** boyle temperature.
     * @param fluid fluid input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float boyleTemperature(FluidF32 fluid, float tLo, float tHi) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_boyle_temperature_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, tLo, tHi, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** surface tension.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double surfaceTension(AncillaryTerm[] terms, double tCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_surface_tension", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** surface tension dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double surfaceTensionDt(AncillaryTerm[] terms, double tCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_surface_tension_dt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary pressure dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryPressureDt(AncillaryTerm[] terms, double tCrit, double pCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_pressure_dt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary liquid density dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryLiquidDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_liquid_density_dt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary vapor density dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryVaporDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_vapor_density_dt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** ancillary temperature.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param tMin tMin input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double ancillaryTemperature(AncillaryTerm[] terms, double tCrit, double pCrit, double tMin, double p) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_temperature", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, tMin, p, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** sinh cosh terms.
     * @param sinh sinh input or derivative output; molar SI units
     * @param cosh cosh input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs sinhCoshTerms(PlanckEinstein[] sinh, PlanckEinstein[] cosh, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_sinh_cosh_terms",
            "rm_helmholtz_planck_einstein *;size_t;rm_helmholtz_planck_einstein *;size_t;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 5, sinh, sinh.length, cosh, cosh.length, tau);
    }
    /** double exp terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs doubleExpTerms(DoubleExpTerm[] terms, double delta, double tau) {
        return Native.result(Derivs.class, "rm_helmholtz_double_exp_terms",
            "rm_helmholtz_double_exp_term *;size_t;double;double;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** spinodal densities.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return Spinodal result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Spinodal spinodalDensities(Fluid fluid, double t) {
        return Native.result(Spinodal.class, "rm_helmholtz_spinodal_densities",
            "rm_helmholtz_fluid *;double;rm_helmholtz_spinodal *;rm_helmholtz_error_detail *", 2, fluid, t);
    }
    /** saturation p from ancillary.
     * @param fluid fluid input or derivative output; molar SI units
     * @param pressure pressure input or derivative output; molar SI units
     * @param liquid liquid input or derivative output; molar SI units
     * @param vapor vapor input or derivative output; molar SI units
     * @param tMin tMin input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @return SaturationPValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationPValues saturationPFromAncillary(Fluid fluid, AncillaryTerm[] pressure, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double tMin, double p) {
        return Native.result(SaturationPValues.class, "rm_helmholtz_saturation_p_from_ancillary",
            "rm_helmholtz_fluid *;rm_helmholtz_ancillary_term *;size_t;rm_helmholtz_ancillary_term *;size_t;rm_helmholtz_ancillary_term *;size_t;double;double;rm_helmholtz_saturation_p_values *;rm_helmholtz_error_detail *", 9, fluid, pressure, pressure.length, liquid, liquid.length, vapor, vapor.length, tMin, p);
    }
    /** surface tension.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float surfaceTension(AncillaryTermF32[] terms, float tCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_surface_tension_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** surface tension dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float surfaceTensionDt(AncillaryTermF32[] terms, float tCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_surface_tension_dt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary pressure dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryPressureDt(AncillaryTermF32[] terms, float tCrit, float pCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_pressure_dt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary liquid density dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryLiquidDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_liquid_density_dt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary vapor density dt.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param rhoCrit rhoCrit input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryVaporDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_vapor_density_dt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, rhoCrit, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** ancillary temperature.
     * @param terms terms input or derivative output; molar SI units
     * @param tCrit tCrit input or derivative output; molar SI units
     * @param pCrit pCrit input or derivative output; molar SI units
     * @param tMin tMin input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float ancillaryTemperature(AncillaryTermF32[] terms, float tCrit, float pCrit, float tMin, float p) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_ancillary_temperature_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term_f32 *"), Native.type("size_t"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{terms, terms.length, tCrit, pCrit, tMin, p, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** sinh cosh terms.
     * @param sinh sinh input or derivative output; molar SI units
     * @param cosh cosh input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 sinhCoshTerms(PlanckEinsteinF32[] sinh, PlanckEinsteinF32[] cosh, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_sinh_cosh_terms_f32",
            "rm_helmholtz_planck_einstein_f32 *;size_t;rm_helmholtz_planck_einstein_f32 *;size_t;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 5, sinh, sinh.length, cosh, cosh.length, tau);
    }
    /** double exp terms.
     * @param terms terms input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 doubleExpTerms(DoubleExpTermF32[] terms, float delta, float tau) {
        return Native.result(DerivsF32.class, "rm_helmholtz_double_exp_terms_f32",
            "rm_helmholtz_double_exp_term_f32 *;size_t;float;float;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 4, terms, terms.length, delta, tau);
    }
    /** spinodal densities.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return SpinodalF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SpinodalF32 spinodalDensities(FluidF32 fluid, float t) {
        return Native.result(SpinodalF32.class, "rm_helmholtz_spinodal_densities_f32",
            "rm_helmholtz_fluid_f32 *;float;rm_helmholtz_spinodal_f32 *;rm_helmholtz_error_detail *", 2, fluid, t);
    }
    /** saturation p from ancillary.
     * @param fluid fluid input or derivative output; molar SI units
     * @param pressure pressure input or derivative output; molar SI units
     * @param liquid liquid input or derivative output; molar SI units
     * @param vapor vapor input or derivative output; molar SI units
     * @param tMin tMin input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @return SaturationPValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationPValuesF32 saturationPFromAncillary(FluidF32 fluid, AncillaryTermF32[] pressure, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float tMin, float p) {
        return Native.result(SaturationPValuesF32.class, "rm_helmholtz_saturation_p_from_ancillary_f32",
            "rm_helmholtz_fluid_f32 *;rm_helmholtz_ancillary_term_f32 *;size_t;rm_helmholtz_ancillary_term_f32 *;size_t;rm_helmholtz_ancillary_term_f32 *;size_t;float;float;rm_helmholtz_saturation_p_values_f32 *;rm_helmholtz_error_detail *", 9, fluid, pressure, pressure.length, liquid, liquid.length, vapor, vapor.length, tMin, p);
    }
    /** critical point.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rho0 rho0 input or derivative output; molar SI units
     * @return CriticalPointValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static CriticalPointValues criticalPoint(Fluid fluid, double t0, double rho0) {
        return Native.result(CriticalPointValues.class, "rm_helmholtz_critical_point",
            "rm_helmholtz_fluid *;double;double;rm_helmholtz_critical_point_values *;rm_helmholtz_error_detail *", 3, fluid, t0, rho0);
    }
    /** saturation t from ancillary.
     * @param fluid fluid input or derivative output; molar SI units
     * @param liquid liquid input or derivative output; molar SI units
     * @param vapor vapor input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return SaturationValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValues saturationTFromAncillary(Fluid fluid, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double t) {
        return Native.result(SaturationValues.class, "rm_helmholtz_saturation_t_from_ancillary",
            "rm_helmholtz_fluid *;rm_helmholtz_ancillary_term *;size_t;rm_helmholtz_ancillary_term *;size_t;double;rm_helmholtz_saturation_values *;rm_helmholtz_error_detail *", 6, fluid, liquid, liquid.length, vapor, vapor.length, t);
    }
    /** saturation t from spinodal.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return SaturationValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValues saturationTFromSpinodal(Fluid fluid, double t) {
        return Native.result(SaturationValues.class, "rm_helmholtz_saturation_t_from_spinodal",
            "rm_helmholtz_fluid *;double;rm_helmholtz_saturation_values *;rm_helmholtz_error_detail *", 2, fluid, t);
    }
    /** critical point.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rho0 rho0 input or derivative output; molar SI units
     * @return CriticalPointValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static CriticalPointValuesF32 criticalPoint(FluidF32 fluid, float t0, float rho0) {
        return Native.result(CriticalPointValuesF32.class, "rm_helmholtz_critical_point_f32",
            "rm_helmholtz_fluid_f32 *;float;float;rm_helmholtz_critical_point_values_f32 *;rm_helmholtz_error_detail *", 3, fluid, t0, rho0);
    }
    /** saturation t from ancillary.
     * @param fluid fluid input or derivative output; molar SI units
     * @param liquid liquid input or derivative output; molar SI units
     * @param vapor vapor input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return SaturationValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValuesF32 saturationTFromAncillary(FluidF32 fluid, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float t) {
        return Native.result(SaturationValuesF32.class, "rm_helmholtz_saturation_t_from_ancillary_f32",
            "rm_helmholtz_fluid_f32 *;rm_helmholtz_ancillary_term_f32 *;size_t;rm_helmholtz_ancillary_term_f32 *;size_t;float;rm_helmholtz_saturation_values_f32 *;rm_helmholtz_error_detail *", 6, fluid, liquid, liquid.length, vapor, vapor.length, t);
    }
    /** saturation t from spinodal.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return SaturationValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationValuesF32 saturationTFromSpinodal(FluidF32 fluid, float t) {
        return Native.result(SaturationValuesF32.class, "rm_helmholtz_saturation_t_from_spinodal_f32",
            "rm_helmholtz_fluid_f32 *;float;rm_helmholtz_saturation_values_f32 *;rm_helmholtz_error_detail *", 2, fluid, t);
    }
    /** state derived.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @return StateDerivedValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static StateDerivedValues stateDerived(Fluid fluid, double t, double rho) {
        return Native.result(StateDerivedValues.class, "rm_helmholtz_state_derived",
            "rm_helmholtz_fluid *;double;double;rm_helmholtz_state_derived_values *;rm_helmholtz_error_detail *", 3, fluid, t, rho);
    }
    /** vaporization.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param rhoV0 rhoV0 input or derivative output; molar SI units
     * @return VaporizationValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static VaporizationValues vaporization(Fluid fluid, double t, double rhoL0, double rhoV0) {
        return Native.result(VaporizationValues.class, "rm_helmholtz_vaporization",
            "rm_helmholtz_fluid *;double;double;double;rm_helmholtz_vaporization_values *;rm_helmholtz_error_detail *", 4, fluid, t, rhoL0, rhoV0);
    }
    /** saturation slopes.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param liquid0 liquid0 input or derivative output; molar SI units
     * @param vapor0 vapor0 input or derivative output; molar SI units
     * @return SaturationSlopesValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationSlopesValues saturationSlopes(Fluid fluid, double t, double liquid0, double vapor0) {
        return Native.result(SaturationSlopesValues.class, "rm_helmholtz_saturation_slopes",
            "rm_helmholtz_fluid *;double;double;double;rm_helmholtz_saturation_slopes_values *;rm_helmholtz_error_detail *", 4, fluid, t, liquid0, vapor0);
    }
    /** flash ph.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param h h input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return PxFlash result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static PxFlash flashPh(Fluid fluid, double p, double h, double tLo, double tHi) {
        return Native.result(PxFlash.class, "rm_helmholtz_flash_ph",
            "rm_helmholtz_fluid *;double;double;double;double;rm_helmholtz_px_flash *;rm_helmholtz_error_detail *", 5, fluid, p, h, tLo, tHi);
    }
    /** flash ps.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param s s input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return PxFlash result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static PxFlash flashPs(Fluid fluid, double p, double s, double tLo, double tHi) {
        return Native.result(PxFlash.class, "rm_helmholtz_flash_ps",
            "rm_helmholtz_fluid *;double;double;double;double;rm_helmholtz_px_flash *;rm_helmholtz_error_detail *", 5, fluid, p, s, tLo, tHi);
    }
    /** flash tq.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param quality quality input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return QualityFlash result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static QualityFlash flashTq(Fluid fluid, double t, double quality, double rhoL0, double vaporStart) {
        return Native.result(QualityFlash.class, "rm_helmholtz_flash_tq",
            "rm_helmholtz_fluid *;double;double;double;double;rm_helmholtz_quality_flash *;rm_helmholtz_error_detail *", 5, fluid, t, quality, rhoL0, vaporStart);
    }
    /** flash pq.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param quality quality input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return QualityFlash result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static QualityFlash flashPq(Fluid fluid, double p, double quality, double t0, double rhoL0, double vaporStart) {
        return Native.result(QualityFlash.class, "rm_helmholtz_flash_pq",
            "rm_helmholtz_fluid *;double;double;double;double;double;rm_helmholtz_quality_flash *;rm_helmholtz_error_detail *", 6, fluid, p, quality, t0, rhoL0, vaporStart);
    }
    /** flash trho.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return DensityFlash result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DensityFlash flashTrho(Fluid fluid, double t, double rho, double rhoL0, double vaporStart) {
        return Native.result(DensityFlash.class, "rm_helmholtz_flash_trho",
            "rm_helmholtz_fluid *;double;double;double;double;rm_helmholtz_density_flash *;rm_helmholtz_error_detail *", 5, fluid, t, rho, rhoL0, vaporStart);
    }
    /** virial b dt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double virialBDt(Fluid fluid, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_b_dt", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** joule thomson zero density.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double jouleThomsonZeroDensity(Fluid fluid, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_joule_thomson_zero_density", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** joule thomson inversion zero density.
     * @param fluid fluid input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return double result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static double jouleThomsonInversionZeroDensity(Fluid fluid, double tLo, double tHi) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_joule_thomson_inversion_zero_density", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid *"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, tLo, tHi, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** state derived.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @return StateDerivedValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static StateDerivedValuesF32 stateDerived(FluidF32 fluid, float t, float rho) {
        return Native.result(StateDerivedValuesF32.class, "rm_helmholtz_state_derived_f32",
            "rm_helmholtz_fluid_f32 *;float;float;rm_helmholtz_state_derived_values_f32 *;rm_helmholtz_error_detail *", 3, fluid, t, rho);
    }
    /** vaporization.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param rhoV0 rhoV0 input or derivative output; molar SI units
     * @return VaporizationValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static VaporizationValuesF32 vaporization(FluidF32 fluid, float t, float rhoL0, float rhoV0) {
        return Native.result(VaporizationValuesF32.class, "rm_helmholtz_vaporization_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;rm_helmholtz_vaporization_values_f32 *;rm_helmholtz_error_detail *", 4, fluid, t, rhoL0, rhoV0);
    }
    /** saturation slopes.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param liquid0 liquid0 input or derivative output; molar SI units
     * @param vapor0 vapor0 input or derivative output; molar SI units
     * @return SaturationSlopesValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static SaturationSlopesValuesF32 saturationSlopes(FluidF32 fluid, float t, float liquid0, float vapor0) {
        return Native.result(SaturationSlopesValuesF32.class, "rm_helmholtz_saturation_slopes_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;rm_helmholtz_saturation_slopes_values_f32 *;rm_helmholtz_error_detail *", 4, fluid, t, liquid0, vapor0);
    }
    /** flash ph.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param h h input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return PxFlashF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static PxFlashF32 flashPh(FluidF32 fluid, float p, float h, float tLo, float tHi) {
        return Native.result(PxFlashF32.class, "rm_helmholtz_flash_ph_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;rm_helmholtz_px_flash_f32 *;rm_helmholtz_error_detail *", 5, fluid, p, h, tLo, tHi);
    }
    /** flash ps.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param s s input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return PxFlashF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static PxFlashF32 flashPs(FluidF32 fluid, float p, float s, float tLo, float tHi) {
        return Native.result(PxFlashF32.class, "rm_helmholtz_flash_ps_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;rm_helmholtz_px_flash_f32 *;rm_helmholtz_error_detail *", 5, fluid, p, s, tLo, tHi);
    }
    /** flash tq.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param quality quality input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return QualityFlashF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static QualityFlashF32 flashTq(FluidF32 fluid, float t, float quality, float rhoL0, float vaporStart) {
        return Native.result(QualityFlashF32.class, "rm_helmholtz_flash_tq_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;rm_helmholtz_quality_flash_f32 *;rm_helmholtz_error_detail *", 5, fluid, t, quality, rhoL0, vaporStart);
    }
    /** flash pq.
     * @param fluid fluid input or derivative output; molar SI units
     * @param p p input or derivative output; molar SI units
     * @param quality quality input or derivative output; molar SI units
     * @param t0 t0 input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return QualityFlashF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static QualityFlashF32 flashPq(FluidF32 fluid, float p, float quality, float t0, float rhoL0, float vaporStart) {
        return Native.result(QualityFlashF32.class, "rm_helmholtz_flash_pq_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;float;rm_helmholtz_quality_flash_f32 *;rm_helmholtz_error_detail *", 6, fluid, p, quality, t0, rhoL0, vaporStart);
    }
    /** flash trho.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @param rho rho input or derivative output; molar SI units
     * @param rhoL0 rhoL0 input or derivative output; molar SI units
     * @param vaporStart vaporStart input or derivative output; molar SI units
     * @return DensityFlashF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DensityFlashF32 flashTrho(FluidF32 fluid, float t, float rho, float rhoL0, float vaporStart) {
        return Native.result(DensityFlashF32.class, "rm_helmholtz_flash_trho_f32",
            "rm_helmholtz_fluid_f32 *;float;float;float;float;rm_helmholtz_density_flash_f32 *;rm_helmholtz_error_detail *", 5, fluid, t, rho, rhoL0, vaporStart);
    }
    /** virial b dt.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float virialBDt(FluidF32 fluid, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_virial_b_dt_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** joule thomson zero density.
     * @param fluid fluid input or derivative output; molar SI units
     * @param t t input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float jouleThomsonZeroDensity(FluidF32 fluid, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_joule_thomson_zero_density_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** joule thomson inversion zero density.
     * @param fluid fluid input or derivative output; molar SI units
     * @param tLo tLo input or derivative output; molar SI units
     * @param tHi tHi input or derivative output; molar SI units
     * @return float result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static float jouleThomsonInversionZeroDensity(FluidF32 fluid, float tLo, float tHi) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_joule_thomson_inversion_zero_density_f32", new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_fluid_f32 *"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{fluid, tLo, tHi, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** reducing gerg.
     * @param x x input or derivative output; molar SI units
     * @param pure pure input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param dtDx dtDx input or derivative output; molar SI units
     * @param drhoDx drhoDx input or derivative output; molar SI units
     * @return Reducing result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Reducing reducingGerg(double[] x, PureCritical[] pure, GergPair[] pairs, double[] dtDx, double[] drhoDx) {
        return Native.result(Reducing.class, "rm_helmholtz_reducing_gerg",
            "double *;rm_helmholtz_pure_critical *;size_t;rm_helmholtz_gerg_pair *;size_t;double *;double *;rm_helmholtz_reducing *;rm_helmholtz_error_detail *", 7, x, pure, x.length, pairs, pairs.length, dtDx, drhoDx);
    }
    /** reducing gerg.
     * @param x x input or derivative output; molar SI units
     * @param pure pure input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param dtDx dtDx input or derivative output; molar SI units
     * @param drhoDx drhoDx input or derivative output; molar SI units
     * @return ReducingF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static ReducingF32 reducingGerg(float[] x, PureCriticalF32[] pure, GergPairF32[] pairs, float[] dtDx, float[] drhoDx) {
        return Native.result(ReducingF32.class, "rm_helmholtz_reducing_gerg_f32",
            "float *;rm_helmholtz_pure_critical_f32 *;size_t;rm_helmholtz_gerg_pair_f32 *;size_t;float *;float *;rm_helmholtz_reducing_f32 *;rm_helmholtz_error_detail *", 7, x, pure, x.length, pairs, pairs.length, dtDx, drhoDx);
    }
    /** reducing lj.
     * @param x x input or derivative output; molar SI units
     * @param pure pure input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param dtDx dtDx input or derivative output; molar SI units
     * @param drhoDx drhoDx input or derivative output; molar SI units
     * @return Reducing result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Reducing reducingLj(double[] x, PureCritical[] pure, LjPair[] pairs, double[] dtDx, double[] drhoDx) {
        return Native.result(Reducing.class, "rm_helmholtz_reducing_lj",
            "double *;rm_helmholtz_pure_critical *;size_t;rm_helmholtz_lj_pair *;size_t;double *;double *;rm_helmholtz_reducing *;rm_helmholtz_error_detail *", 7, x, pure, x.length, pairs, pairs.length, dtDx, drhoDx);
    }
    /** reducing lj.
     * @param x x input or derivative output; molar SI units
     * @param pure pure input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param dtDx dtDx input or derivative output; molar SI units
     * @param drhoDx drhoDx input or derivative output; molar SI units
     * @return ReducingF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static ReducingF32 reducingLj(float[] x, PureCriticalF32[] pure, LjPairF32[] pairs, float[] dtDx, float[] drhoDx) {
        return Native.result(ReducingF32.class, "rm_helmholtz_reducing_lj_f32",
            "float *;rm_helmholtz_pure_critical_f32 *;size_t;rm_helmholtz_lj_pair_f32 *;size_t;float *;float *;rm_helmholtz_reducing_f32 *;rm_helmholtz_error_detail *", 7, x, pure, x.length, pairs, pairs.length, dtDx, drhoDx);
    }
    /** mixture alpha.
     * @param x x input or derivative output; molar SI units
     * @param components components input or derivative output; molar SI units
     * @param reducing reducing input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param idealDx idealDx input or derivative output; molar SI units
     * @param residualDx residualDx input or derivative output; molar SI units
     * @return MixtureValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static MixtureValues mixtureAlpha(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx) {
        return Native.result(MixtureValues.class, "rm_helmholtz_mixture_alpha",
            "double *;rm_helmholtz_component *;size_t;rm_helmholtz_reducing *;double;double;double *;double *;rm_helmholtz_mixture_values *;rm_helmholtz_error_detail *", 8, x, components, x.length, reducing, delta, tau, idealDx, residualDx);
    }
    /** mixture alpha.
     * @param x x input or derivative output; molar SI units
     * @param components components input or derivative output; molar SI units
     * @param reducing reducing input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param idealDx idealDx input or derivative output; molar SI units
     * @param residualDx residualDx input or derivative output; molar SI units
     * @return MixtureValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static MixtureValuesF32 mixtureAlpha(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx) {
        return Native.result(MixtureValuesF32.class, "rm_helmholtz_mixture_alpha_f32",
            "float *;rm_helmholtz_component_f32 *;size_t;rm_helmholtz_reducing_f32 *;float;float;float *;float *;rm_helmholtz_mixture_values_f32 *;rm_helmholtz_error_detail *", 8, x, components, x.length, reducing, delta, tau, idealDx, residualDx);
    }
    /** departure.
     * @param x x input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param dx dx input or derivative output; molar SI units
     * @return Derivs result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static Derivs departure(double[] x, DeparturePair[] pairs, double delta, double tau, double[] dx) {
        return Native.result(Derivs.class, "rm_helmholtz_departure",
            "double *;size_t;rm_helmholtz_departure_pair *;size_t;double;double;double *;rm_helmholtz_derivs *;rm_helmholtz_error_detail *", 7, x, x.length, pairs, pairs.length, delta, tau, dx);
    }
    /** departure.
     * @param x x input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param dx dx input or derivative output; molar SI units
     * @return DerivsF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static DerivsF32 departure(float[] x, DeparturePairF32[] pairs, float delta, float tau, float[] dx) {
        return Native.result(DerivsF32.class, "rm_helmholtz_departure_f32",
            "float *;size_t;rm_helmholtz_departure_pair_f32 *;size_t;float;float;float *;rm_helmholtz_derivs_f32 *;rm_helmholtz_error_detail *", 7, x, x.length, pairs, pairs.length, delta, tau, dx);
    }
    /** mixture alpha departure.
     * @param x x input or derivative output; molar SI units
     * @param components components input or derivative output; molar SI units
     * @param reducing reducing input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param idealDx idealDx input or derivative output; molar SI units
     * @param residualDx residualDx input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @return MixtureValues result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static MixtureValues mixtureAlphaDeparture(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx, DeparturePair[] pairs) {
        return Native.result(MixtureValues.class, "rm_helmholtz_mixture_alpha_departure",
            "double *;rm_helmholtz_component *;size_t;rm_helmholtz_reducing *;double;double;double *;double *;rm_helmholtz_mixture_values *;rm_helmholtz_departure_pair *;size_t;rm_helmholtz_error_detail *", 8, x, components, x.length, reducing, delta, tau, idealDx, residualDx, pairs, pairs.length);
    }
    /** mixture alpha departure.
     * @param x x input or derivative output; molar SI units
     * @param components components input or derivative output; molar SI units
     * @param reducing reducing input or derivative output; molar SI units
     * @param delta delta input or derivative output; molar SI units
     * @param tau tau input or derivative output; molar SI units
     * @param idealDx idealDx input or derivative output; molar SI units
     * @param residualDx residualDx input or derivative output; molar SI units
     * @param pairs pairs input or derivative output; molar SI units
     * @return MixtureValuesF32 result
     * @throws HelmholtzException if the model or inputs are rejected
     */
    public static MixtureValuesF32 mixtureAlphaDeparture(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx, DeparturePairF32[] pairs) {
        return Native.result(MixtureValuesF32.class, "rm_helmholtz_mixture_alpha_departure_f32",
            "float *;rm_helmholtz_component_f32 *;size_t;rm_helmholtz_reducing_f32 *;float;float;float *;float *;rm_helmholtz_mixture_values_f32 *;rm_helmholtz_departure_pair_f32 *;size_t;rm_helmholtz_error_detail *", 8, x, components, x.length, reducing, delta, tau, idealDx, residualDx, pairs, pairs.length);
    }
    /** water viscosity.
     * @param t K, finite and positive
     * @param rho kg/m3, finite and nonnegative
     * @return Pa s
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double waterViscosity(double t, double rho) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_viscosity", new java.lang.foreign.MemoryLayout[]{Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** water viscosity enhanced.
     * @param t K
     * @param rho kg/m3
     * @param drhoDp kg/(m3 Pa), finite and nonnegative
     * @param drhoDpRef kg/(m3 Pa) at 970.644 K
     * @return Pa s
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double waterViscosityEnhanced(double t, double rho, double drhoDp, double drhoDpRef) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_viscosity_enhanced", new java.lang.foreign.MemoryLayout[]{Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, drhoDp, drhoDpRef, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** water conductivity.
     * @param t K, finite and positive
     * @param rho kg/m3, finite and nonnegative
     * @return W/(m K)
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double waterConductivity(double t, double rho) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_conductivity", new java.lang.foreign.MemoryLayout[]{Native.type("double"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** water conductivity enhanced.
     * @param t K
     * @param rho kg/m3
     * @param critical EOS inputs; cp >= cv > 0, viscosity > 0, derivatives >= 0
     * @return W/(m K)
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double waterConductivityEnhanced(double t, double rho, WaterConductivityCritical critical) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_conductivity_enhanced", new java.lang.foreign.MemoryLayout[]{Native.type("double"), Native.type("double"), Native.type("rm_helmholtz_water_conductivity_critical *"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, critical, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** melting pressure.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @param t K, inside the ice melting range
     * @return Pa
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double meltingPressure(int ice, double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_melting_pressure", new java.lang.foreign.MemoryLayout[]{Native.type("int32_t"), Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{ice, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** melting range.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @return K bounds
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static MeltingRangeValues meltingRange(int ice) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("rm_helmholtz_melting_range_values"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_melting_range", new java.lang.foreign.MemoryLayout[]{Native.type("int32_t"), Native.type("rm_helmholtz_melting_range *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{ice, result, detail});
            return (MeltingRangeValues) Native.read(MeltingRangeValues.class, result);
        }
    }
    /** sublimation pressure.
     * @param t K, 50 to 273.16 inclusive
     * @return Pa
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static double sublimationPressure(double t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("double"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_sublimation_pressure", new java.lang.foreign.MemoryLayout[]{Native.type("double"), Native.type("double *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** water viscosity.
     * @param t K, finite and positive
     * @param rho kg/m3, finite and nonnegative
     * @return Pa s
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float waterViscosity(float t, float rho) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_viscosity_f32", new java.lang.foreign.MemoryLayout[]{Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** water viscosity enhanced.
     * @param t K
     * @param rho kg/m3
     * @param drhoDp kg/(m3 Pa), finite and nonnegative
     * @param drhoDpRef kg/(m3 Pa) at 970.644 K
     * @return Pa s
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float waterViscosityEnhanced(float t, float rho, float drhoDp, float drhoDpRef) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_viscosity_enhanced_f32", new java.lang.foreign.MemoryLayout[]{Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, drhoDp, drhoDpRef, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** water conductivity.
     * @param t K, finite and positive
     * @param rho kg/m3, finite and nonnegative
     * @return W/(m K)
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float waterConductivity(float t, float rho) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_conductivity_f32", new java.lang.foreign.MemoryLayout[]{Native.type("float"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** water conductivity enhanced.
     * @param t K
     * @param rho kg/m3
     * @param critical EOS inputs; cp >= cv > 0, viscosity > 0, derivatives >= 0
     * @return W/(m K)
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float waterConductivityEnhanced(float t, float rho, WaterConductivityCriticalF32 critical) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_water_conductivity_enhanced_f32", new java.lang.foreign.MemoryLayout[]{Native.type("float"), Native.type("float"), Native.type("rm_helmholtz_water_conductivity_critical_f32 *"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, rho, critical, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** melting pressure.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @param t K, inside the ice melting range
     * @return Pa
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float meltingPressure(int ice, float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_melting_pressure_f32", new java.lang.foreign.MemoryLayout[]{Native.type("int32_t"), Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{ice, t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** melting range.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @param precision single precision selector; value ignored
     * @return K bounds
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static MeltingRangeValuesF32 meltingRange(int ice, float precision) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("rm_helmholtz_melting_range_values_f32"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_melting_range_f32", new java.lang.foreign.MemoryLayout[]{Native.type("int32_t"), Native.type("rm_helmholtz_melting_range_f32 *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{ice, result, detail});
            return (MeltingRangeValuesF32) Native.read(MeltingRangeValuesF32.class, result);
        }
    }
    /** sublimation pressure.
     * @param t K, 50 to 273.16 inclusive
     * @return Pa
     * @throws HelmholtzException if inputs are rejected or no finite value exists
     */
    public static float sublimationPressure(float t) {
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var result = arena.allocate(Native.type("float"));
            var detail = arena.allocate(Native.DETAIL);
            Native.call(arena, "rm_helmholtz_sublimation_pressure_f32", new java.lang.foreign.MemoryLayout[]{Native.type("float"), Native.type("float *"), Native.type("rm_helmholtz_error_detail *")}, new Object[]{t, result, detail});
            return result.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0);
        }
    }
    // Measured overloads and array-based propagation, calling the C _propagate exports.
    /** Measured form of ancillary_pressure: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param pCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryPressure(AncillaryTerm[] terms, double tCrit, double pCrit, Measured t) {
        return Propagation.measured("ancillary_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, pCrit}, t);
    }
    /** Propagate uncertainty of ancillary_pressure through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param pCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryPressurePropagate(AncillaryTerm[] terms, double tCrit, double pCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, pCrit}, value, stdDev, correlation);
    }
    /** Measured form of ancillary_pressure_dt: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param pCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryPressureDt(AncillaryTerm[] terms, double tCrit, double pCrit, Measured t) {
        return Propagation.measured("ancillary_pressure_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, pCrit}, t);
    }
    /** Propagate uncertainty of ancillary_pressure_dt through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param pCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryPressureDtPropagate(AncillaryTerm[] terms, double tCrit, double pCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_pressure_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, pCrit}, value, stdDev, correlation);
    }
    /** Measured form of ancillary_liquid_density: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryLiquidDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, Measured t) {
        return Propagation.measured("ancillary_liquid_density", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, t);
    }
    /** Propagate uncertainty of ancillary_liquid_density through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryLiquidDensityPropagate(AncillaryTerm[] terms, double tCrit, double rhoCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_liquid_density", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, value, stdDev, correlation);
    }
    /** Measured form of ancillary_liquid_density_dt: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryLiquidDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, Measured t) {
        return Propagation.measured("ancillary_liquid_density_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, t);
    }
    /** Propagate uncertainty of ancillary_liquid_density_dt through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryLiquidDensityDtPropagate(AncillaryTerm[] terms, double tCrit, double rhoCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_liquid_density_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, value, stdDev, correlation);
    }
    /** Measured form of ancillary_vapor_density: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryVaporDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, Measured t) {
        return Propagation.measured("ancillary_vapor_density", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, t);
    }
    /** Propagate uncertainty of ancillary_vapor_density through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryVaporDensityPropagate(AncillaryTerm[] terms, double tCrit, double rhoCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_vapor_density", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, value, stdDev, correlation);
    }
    /** Measured form of ancillary_vapor_density_dt: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryVaporDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, Measured t) {
        return Propagation.measured("ancillary_vapor_density_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, t);
    }
    /** Propagate uncertainty of ancillary_vapor_density_dt through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param rhoCrit critical value, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain ancillaryVaporDensityDtPropagate(AncillaryTerm[] terms, double tCrit, double rhoCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("ancillary_vapor_density_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double"), Native.type("double")}, new Object[]{terms, terms.length, tCrit, rhoCrit}, value, stdDev, correlation);
    }
    /** Measured form of surface_tension: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain surfaceTension(AncillaryTerm[] terms, double tCrit, Measured t) {
        return Propagation.measured("surface_tension", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double")}, new Object[]{terms, terms.length, tCrit}, t);
    }
    /** Propagate uncertainty of surface_tension through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain surfaceTensionPropagate(AncillaryTerm[] terms, double tCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("surface_tension", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double")}, new Object[]{terms, terms.length, tCrit}, value, stdDev, correlation);
    }
    /** Measured form of surface_tension_dt: one Measured argument per numeric input, in plain-call order.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain surfaceTensionDt(AncillaryTerm[] terms, double tCrit, Measured t) {
        return Propagation.measured("surface_tension_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double")}, new Object[]{terms, terms.length, tCrit}, t);
    }
    /** Propagate uncertainty of surface_tension_dt through the C export on arrays.
     * @param terms ancillary terms
     * @param tCrit critical temperature, exact
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain surfaceTensionDtPropagate(AncillaryTerm[] terms, double tCrit, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("surface_tension_dt", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("rm_helmholtz_ancillary_term *"), Native.type("size_t"), Native.type("double")}, new Object[]{terms, terms.length, tCrit}, value, stdDev, correlation);
    }
    /** Measured form of water_viscosity: one Measured argument per numeric input, in plain-call order.
     * @param t measured input t
     * @param rho measured input rho
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterViscosity(Measured t, Measured rho) {
        return Propagation.measured("water_viscosity", new String[]{"t", "rho"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, t, rho);
    }
    /** Propagate uncertainty of water_viscosity through the C export on arrays.
     * @param value input values, in the order t, rho
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterViscosityPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("water_viscosity", new String[]{"t", "rho"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, value, stdDev, correlation);
    }
    /** Measured form of water_viscosity_enhanced: one Measured argument per numeric input, in plain-call order.
     * @param t measured input t
     * @param rho measured input rho
     * @param drhoDp measured input drho_dp
     * @param drhoDpRef measured input drho_dp_ref
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterViscosityEnhanced(Measured t, Measured rho, Measured drhoDp, Measured drhoDpRef) {
        return Propagation.measured("water_viscosity_enhanced", new String[]{"t", "rho", "drho_dp", "drho_dp_ref"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, t, rho, drhoDp, drhoDpRef);
    }
    /** Propagate uncertainty of water_viscosity_enhanced through the C export on arrays.
     * @param value input values, in the order t, rho, drho_dp, drho_dp_ref
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterViscosityEnhancedPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("water_viscosity_enhanced", new String[]{"t", "rho", "drho_dp", "drho_dp_ref"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, value, stdDev, correlation);
    }
    /** Measured form of water_conductivity: one Measured argument per numeric input, in plain-call order.
     * @param t measured input t
     * @param rho measured input rho
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterConductivity(Measured t, Measured rho) {
        return Propagation.measured("water_conductivity", new String[]{"t", "rho"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, t, rho);
    }
    /** Propagate uncertainty of water_conductivity through the C export on arrays.
     * @param value input values, in the order t, rho
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterConductivityPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("water_conductivity", new String[]{"t", "rho"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, value, stdDev, correlation);
    }
    /** Measured form of water_conductivity_enhanced: one Measured argument per numeric input, in plain-call order.
     * @param t measured input t
     * @param rho measured input rho
     * @param cp measured input cp
     * @param cv measured input cv
     * @param viscosity measured input viscosity
     * @param drhoDp measured input drho_dp
     * @param drhoDpRef measured input drho_dp_ref
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterConductivityEnhanced(Measured t, Measured rho, Measured cp, Measured cv, Measured viscosity, Measured drhoDp, Measured drhoDpRef) {
        return Propagation.measured("water_conductivity_enhanced", new String[]{"t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, t, rho, cp, cv, viscosity, drhoDp, drhoDpRef);
    }
    /** Propagate uncertainty of water_conductivity_enhanced through the C export on arrays.
     * @param value input values, in the order t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain waterConductivityEnhancedPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("water_conductivity_enhanced", new String[]{"t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, value, stdDev, correlation);
    }
    /** Measured form of melting_pressure: one Measured argument per numeric input, in plain-call order.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain meltingPressure(int ice, Measured t) {
        return Propagation.measured("melting_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("int32_t")}, new Object[]{ice}, t);
    }
    /** Propagate uncertainty of melting_pressure through the C export on arrays.
     * @param ice 0 Ih, 1 III, 2 V, 3 VI, 4 VII
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain meltingPressurePropagate(int ice, double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("melting_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[]{Native.type("int32_t")}, new Object[]{ice}, value, stdDev, correlation);
    }
    /** Measured form of sublimation_pressure: one Measured argument per numeric input, in plain-call order.
     * @param t measured input t
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain sublimationPressure(Measured t) {
        return Propagation.measured("sublimation_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, t);
    }
    /** Propagate uncertainty of sublimation_pressure through the C export on arrays.
     * @param value input values, in the order t
     * @param stdDev input standard deviations
     * @param correlation n by n correlation matrix, or null for identity
     * @return value, standard deviation, gradient and warnings
     * @throws HelmholtzException on a native error or when the output is unavailable
     */
    public static Uncertain sublimationPressurePropagate(double[] value, double[] stdDev, double[][] correlation) {
        return Propagation.run("sublimation_pressure", new String[]{"t"}, new java.lang.foreign.MemoryLayout[0], new Object[]{}, value, stdDev, correlation);
    }
}
