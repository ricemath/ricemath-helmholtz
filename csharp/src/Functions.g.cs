// Written from capi/include/ricemath_helmholtz.h.
#nullable enable
namespace RiceMath.Helmholtz;

public static partial class Helmholtz
{
    /// <summary>Calls rm_helmholtz_alpha0.</summary>
    public static unsafe Derivs Alpha0(Ideal ideal, double delta, double tau)
    {
        using var pins = new Pins();
        var raw_ideal = ideal.ToRaw(pins);
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_alpha0(&raw_ideal, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_alpha0_f32.</summary>
    public static unsafe DerivsF32 Alpha0(IdealF32 ideal, float delta, float tau)
    {
        using var pins = new Pins();
        var raw_ideal = ideal.ToRaw(pins);
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_alpha0_f32(&raw_ideal, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_alphar.</summary>
    public static unsafe Derivs Alphar(Residual residual, double delta, double tau)
    {
        using var pins = new Pins();
        var raw_residual = residual.ToRaw(pins);
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_alphar(&raw_residual, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_alphar_f32.</summary>
    public static unsafe DerivsF32 Alphar(ResidualF32 residual, float delta, float tau)
    {
        using var pins = new Pins();
        var raw_residual = residual.ToRaw(pins);
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_alphar_f32(&raw_residual, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_power_terms.</summary>
    public static unsafe Derivs PowerTerms(System.ReadOnlySpan<PowerTerm> terms, double delta, double tau)
    {
        using var pins = new Pins();
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_power_terms(PowerTerm.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Array form of PowerTerms.</summary>
    public static Derivs PowerTerms(PowerTerm[] terms, double delta, double tau) => PowerTerms((System.ReadOnlySpan<PowerTerm>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_power_terms_f32.</summary>
    public static unsafe DerivsF32 PowerTerms(System.ReadOnlySpan<PowerTermF32> terms, float delta, float tau)
    {
        using var pins = new Pins();
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_power_terms_f32(PowerTermF32.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Array form of PowerTerms.</summary>
    public static DerivsF32 PowerTerms(PowerTermF32[] terms, float delta, float tau) => PowerTerms((System.ReadOnlySpan<PowerTermF32>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_gauss_terms.</summary>
    public static unsafe Derivs GaussTerms(System.ReadOnlySpan<GaussTerm> terms, double delta, double tau)
    {
        using var pins = new Pins();
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_gauss_terms(GaussTerm.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Array form of GaussTerms.</summary>
    public static Derivs GaussTerms(GaussTerm[] terms, double delta, double tau) => GaussTerms((System.ReadOnlySpan<GaussTerm>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_gauss_terms_f32.</summary>
    public static unsafe DerivsF32 GaussTerms(System.ReadOnlySpan<GaussTermF32> terms, float delta, float tau)
    {
        using var pins = new Pins();
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_gauss_terms_f32(GaussTermF32.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Array form of GaussTerms.</summary>
    public static DerivsF32 GaussTerms(GaussTermF32[] terms, float delta, float tau) => GaussTerms((System.ReadOnlySpan<GaussTermF32>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_nonanalytic_terms.</summary>
    public static unsafe Derivs NonanalyticTerms(System.ReadOnlySpan<NonanalyticTerm> terms, double delta, double tau)
    {
        using var pins = new Pins();
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_nonanalytic_terms(NonanalyticTerm.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Array form of NonanalyticTerms.</summary>
    public static Derivs NonanalyticTerms(NonanalyticTerm[] terms, double delta, double tau) => NonanalyticTerms((System.ReadOnlySpan<NonanalyticTerm>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_nonanalytic_terms_f32.</summary>
    public static unsafe DerivsF32 NonanalyticTerms(System.ReadOnlySpan<NonanalyticTermF32> terms, float delta, float tau)
    {
        using var pins = new Pins();
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_nonanalytic_terms_f32(NonanalyticTermF32.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Array form of NonanalyticTerms.</summary>
    public static DerivsF32 NonanalyticTerms(NonanalyticTermF32[] terms, float delta, float tau) => NonanalyticTerms((System.ReadOnlySpan<NonanalyticTermF32>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_ancillary_pressure.</summary>
    public static unsafe double AncillaryPressure(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_pressure(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryPressure.</summary>
    public static double AncillaryPressure(AncillaryTerm[] terms, double tCrit, double pCrit, double t) => AncillaryPressure((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, pCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_liquid_density.</summary>
    public static unsafe double AncillaryLiquidDensity(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_liquid_density(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryLiquidDensity.</summary>
    public static double AncillaryLiquidDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) => AncillaryLiquidDensity((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_vapor_density.</summary>
    public static unsafe double AncillaryVaporDensity(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_vapor_density(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryVaporDensity.</summary>
    public static double AncillaryVaporDensity(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) => AncillaryVaporDensity((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_state.</summary>
    public static unsafe StateValues State(Fluid fluid, double t, double rho)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawStateValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_state(&raw_fluid, t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return StateValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_density_pt.</summary>
    public static unsafe double DensityPt(Fluid fluid, double p, double t, int phase)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_density_pt(&raw_fluid, p, t, phase, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_flash_pt.</summary>
    public static unsafe FlashValues FlashPt(Fluid fluid, double p, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawFlashValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_pt(&raw_fluid, p, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return FlashValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_t.</summary>
    public static unsafe SaturationValues SaturationT(Fluid fluid, double t, double rhoL0, double vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t(&raw_fluid, t, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_p.</summary>
    public static unsafe SaturationPValues SaturationP(Fluid fluid, double p, double t0, double rhoL0, double vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationPValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_p(&raw_fluid, p, t0, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationPValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_virial_b.</summary>
    public static unsafe double VirialB(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_b(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_virial_c.</summary>
    public static unsafe double VirialC(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_c(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_boyle_temperature.</summary>
    public static unsafe double BoyleTemperature(Fluid fluid, double tLo, double tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_boyle_temperature(&raw_fluid, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_ancillary_pressure_f32.</summary>
    public static unsafe float AncillaryPressure(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float pCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_pressure_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryPressure.</summary>
    public static float AncillaryPressure(AncillaryTermF32[] terms, float tCrit, float pCrit, float t) => AncillaryPressure((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, pCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_liquid_density_f32.</summary>
    public static unsafe float AncillaryLiquidDensity(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float rhoCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_liquid_density_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryLiquidDensity.</summary>
    public static float AncillaryLiquidDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) => AncillaryLiquidDensity((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_vapor_density_f32.</summary>
    public static unsafe float AncillaryVaporDensity(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float rhoCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_vapor_density_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryVaporDensity.</summary>
    public static float AncillaryVaporDensity(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) => AncillaryVaporDensity((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_state_f32.</summary>
    public static unsafe StateValuesF32 State(FluidF32 fluid, float t, float rho)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawStateValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_state_f32(&raw_fluid, t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return StateValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_density_pt_f32.</summary>
    public static unsafe float DensityPt(FluidF32 fluid, float p, float t, int phase)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_density_pt_f32(&raw_fluid, p, t, phase, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_flash_pt_f32.</summary>
    public static unsafe FlashValuesF32 FlashPt(FluidF32 fluid, float p, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawFlashValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_pt_f32(&raw_fluid, p, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return FlashValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_t_f32.</summary>
    public static unsafe SaturationValuesF32 SaturationT(FluidF32 fluid, float t, float rhoL0, float vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t_f32(&raw_fluid, t, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_p_f32.</summary>
    public static unsafe SaturationPValuesF32 SaturationP(FluidF32 fluid, float p, float t0, float rhoL0, float vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationPValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_p_f32(&raw_fluid, p, t0, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationPValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_virial_b_f32.</summary>
    public static unsafe float VirialB(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_b_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_virial_c_f32.</summary>
    public static unsafe float VirialC(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_c_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_boyle_temperature_f32.</summary>
    public static unsafe float BoyleTemperature(FluidF32 fluid, float tLo, float tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_boyle_temperature_f32(&raw_fluid, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_viscosity.</summary>
    public static unsafe double WaterViscosity(double t, double rho)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_viscosity(t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_viscosity_enhanced.</summary>
    public static unsafe double WaterViscosityEnhanced(double t, double rho, double drhoDp, double drhoDpRef)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_viscosity_enhanced(t, rho, drhoDp, drhoDpRef, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_conductivity.</summary>
    public static unsafe double WaterConductivity(double t, double rho)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_conductivity(t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_conductivity_enhanced.</summary>
    public static unsafe double WaterConductivityEnhanced(double t, double rho, WaterConductivityCritical critical)
    {
        using var pins = new Pins();
        var raw_critical = critical.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_conductivity_enhanced(t, rho, &raw_critical, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_melting_pressure.</summary>
    public static unsafe double MeltingPressure(int ice, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_melting_pressure(ice, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_melting_range.</summary>
    public static unsafe MeltingRangeValues MeltingRange(int ice)
    {
        using var pins = new Pins();
        RawMeltingRangeValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_melting_range(ice, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return MeltingRangeValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_sublimation_pressure.</summary>
    public static unsafe double SublimationPressure(double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_sublimation_pressure(t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_viscosity_f32.</summary>
    public static unsafe float WaterViscosity(float t, float rho)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_viscosity_f32(t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_viscosity_enhanced_f32.</summary>
    public static unsafe float WaterViscosityEnhanced(float t, float rho, float drhoDp, float drhoDpRef)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_viscosity_enhanced_f32(t, rho, drhoDp, drhoDpRef, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_conductivity_f32.</summary>
    public static unsafe float WaterConductivity(float t, float rho)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_conductivity_f32(t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_water_conductivity_enhanced_f32.</summary>
    public static unsafe float WaterConductivityEnhanced(float t, float rho, WaterConductivityCriticalF32 critical)
    {
        using var pins = new Pins();
        var raw_critical = critical.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_water_conductivity_enhanced_f32(t, rho, &raw_critical, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_melting_pressure_f32.</summary>
    public static unsafe float MeltingPressure(int ice, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_melting_pressure_f32(ice, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_melting_range_f32.</summary>
    public static unsafe MeltingRangeValuesF32 MeltingRangeF32(int ice)
    {
        using var pins = new Pins();
        RawMeltingRangeValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_melting_range_f32(ice, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return MeltingRangeValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_sublimation_pressure_f32.</summary>
    public static unsafe float SublimationPressure(float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_sublimation_pressure_f32(t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_surface_tension.</summary>
    public static unsafe double SurfaceTension(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_surface_tension(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of SurfaceTension.</summary>
    public static double SurfaceTension(AncillaryTerm[] terms, double tCrit, double t) => SurfaceTension((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, t);

    /// <summary>Calls rm_helmholtz_surface_tension_dt.</summary>
    public static unsafe double SurfaceTensionDt(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_surface_tension_dt(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of SurfaceTensionDt.</summary>
    public static double SurfaceTensionDt(AncillaryTerm[] terms, double tCrit, double t) => SurfaceTensionDt((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_pressure_dt.</summary>
    public static unsafe double AncillaryPressureDt(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_pressure_dt(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryPressureDt.</summary>
    public static double AncillaryPressureDt(AncillaryTerm[] terms, double tCrit, double pCrit, double t) => AncillaryPressureDt((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, pCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_liquid_density_dt.</summary>
    public static unsafe double AncillaryLiquidDensityDt(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_liquid_density_dt(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryLiquidDensityDt.</summary>
    public static double AncillaryLiquidDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) => AncillaryLiquidDensityDt((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_vapor_density_dt.</summary>
    public static unsafe double AncillaryVaporDensityDt(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, double t)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_vapor_density_dt(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryVaporDensityDt.</summary>
    public static double AncillaryVaporDensityDt(AncillaryTerm[] terms, double tCrit, double rhoCrit, double t) => AncillaryVaporDensityDt((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_temperature.</summary>
    public static unsafe double AncillaryTemperature(System.ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, double tMin, double p)
    {
        using var pins = new Pins();
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_temperature(AncillaryTerm.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, tMin, p, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryTemperature.</summary>
    public static double AncillaryTemperature(AncillaryTerm[] terms, double tCrit, double pCrit, double tMin, double p) => AncillaryTemperature((System.ReadOnlySpan<AncillaryTerm>)terms, tCrit, pCrit, tMin, p);

    /// <summary>Calls rm_helmholtz_sinh_cosh_terms.</summary>
    public static unsafe Derivs SinhCoshTerms(System.ReadOnlySpan<PlanckEinstein> sinh, System.ReadOnlySpan<PlanckEinstein> cosh, double tau)
    {
        using var pins = new Pins();
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_sinh_cosh_terms(PlanckEinstein.PinSpan(sinh, pins), (nuint)sinh.Length, PlanckEinstein.PinSpan(cosh, pins), (nuint)cosh.Length, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Array form of SinhCoshTerms.</summary>
    public static Derivs SinhCoshTerms(PlanckEinstein[] sinh, PlanckEinstein[] cosh, double tau) => SinhCoshTerms((System.ReadOnlySpan<PlanckEinstein>)sinh, (System.ReadOnlySpan<PlanckEinstein>)cosh, tau);

    /// <summary>Calls rm_helmholtz_double_exp_terms.</summary>
    public static unsafe Derivs DoubleExpTerms(System.ReadOnlySpan<DoubleExpTerm> terms, double delta, double tau)
    {
        using var pins = new Pins();
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_double_exp_terms(DoubleExpTerm.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Derivs.FromRaw(result);
    }

    /// <summary>Array form of DoubleExpTerms.</summary>
    public static Derivs DoubleExpTerms(DoubleExpTerm[] terms, double delta, double tau) => DoubleExpTerms((System.ReadOnlySpan<DoubleExpTerm>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_spinodal_densities.</summary>
    public static unsafe Spinodal SpinodalDensities(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSpinodal result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_spinodal_densities(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return Spinodal.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_p_from_ancillary.</summary>
    public static unsafe SaturationPValues SaturationPFromAncillary(Fluid fluid, System.ReadOnlySpan<AncillaryTerm> pressure, System.ReadOnlySpan<AncillaryTerm> liquid, System.ReadOnlySpan<AncillaryTerm> vapor, double tMin, double p)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationPValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_p_from_ancillary(&raw_fluid, AncillaryTerm.PinSpan(pressure, pins), (nuint)pressure.Length, AncillaryTerm.PinSpan(liquid, pins), (nuint)liquid.Length, AncillaryTerm.PinSpan(vapor, pins), (nuint)vapor.Length, tMin, p, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationPValues.FromRaw(result);
    }

    /// <summary>Array form of SaturationPFromAncillary.</summary>
    public static SaturationPValues SaturationPFromAncillary(Fluid fluid, AncillaryTerm[] pressure, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double tMin, double p) => SaturationPFromAncillary(fluid, (System.ReadOnlySpan<AncillaryTerm>)pressure, (System.ReadOnlySpan<AncillaryTerm>)liquid, (System.ReadOnlySpan<AncillaryTerm>)vapor, tMin, p);

    /// <summary>Calls rm_helmholtz_surface_tension_f32.</summary>
    public static unsafe float SurfaceTension(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_surface_tension_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of SurfaceTension.</summary>
    public static float SurfaceTension(AncillaryTermF32[] terms, float tCrit, float t) => SurfaceTension((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, t);

    /// <summary>Calls rm_helmholtz_surface_tension_dt_f32.</summary>
    public static unsafe float SurfaceTensionDt(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_surface_tension_dt_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of SurfaceTensionDt.</summary>
    public static float SurfaceTensionDt(AncillaryTermF32[] terms, float tCrit, float t) => SurfaceTensionDt((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_pressure_dt_f32.</summary>
    public static unsafe float AncillaryPressureDt(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float pCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_pressure_dt_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryPressureDt.</summary>
    public static float AncillaryPressureDt(AncillaryTermF32[] terms, float tCrit, float pCrit, float t) => AncillaryPressureDt((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, pCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_liquid_density_dt_f32.</summary>
    public static unsafe float AncillaryLiquidDensityDt(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float rhoCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_liquid_density_dt_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryLiquidDensityDt.</summary>
    public static float AncillaryLiquidDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) => AncillaryLiquidDensityDt((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_vapor_density_dt_f32.</summary>
    public static unsafe float AncillaryVaporDensityDt(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float rhoCrit, float t)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_vapor_density_dt_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, rhoCrit, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryVaporDensityDt.</summary>
    public static float AncillaryVaporDensityDt(AncillaryTermF32[] terms, float tCrit, float rhoCrit, float t) => AncillaryVaporDensityDt((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, rhoCrit, t);

    /// <summary>Calls rm_helmholtz_ancillary_temperature_f32.</summary>
    public static unsafe float AncillaryTemperature(System.ReadOnlySpan<AncillaryTermF32> terms, float tCrit, float pCrit, float tMin, float p)
    {
        using var pins = new Pins();
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_ancillary_temperature_f32(AncillaryTermF32.PinSpan(terms, pins), (nuint)terms.Length, tCrit, pCrit, tMin, p, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Array form of AncillaryTemperature.</summary>
    public static float AncillaryTemperature(AncillaryTermF32[] terms, float tCrit, float pCrit, float tMin, float p) => AncillaryTemperature((System.ReadOnlySpan<AncillaryTermF32>)terms, tCrit, pCrit, tMin, p);

    /// <summary>Calls rm_helmholtz_sinh_cosh_terms_f32.</summary>
    public static unsafe DerivsF32 SinhCoshTerms(System.ReadOnlySpan<PlanckEinsteinF32> sinh, System.ReadOnlySpan<PlanckEinsteinF32> cosh, float tau)
    {
        using var pins = new Pins();
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_sinh_cosh_terms_f32(PlanckEinsteinF32.PinSpan(sinh, pins), (nuint)sinh.Length, PlanckEinsteinF32.PinSpan(cosh, pins), (nuint)cosh.Length, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Array form of SinhCoshTerms.</summary>
    public static DerivsF32 SinhCoshTerms(PlanckEinsteinF32[] sinh, PlanckEinsteinF32[] cosh, float tau) => SinhCoshTerms((System.ReadOnlySpan<PlanckEinsteinF32>)sinh, (System.ReadOnlySpan<PlanckEinsteinF32>)cosh, tau);

    /// <summary>Calls rm_helmholtz_double_exp_terms_f32.</summary>
    public static unsafe DerivsF32 DoubleExpTerms(System.ReadOnlySpan<DoubleExpTermF32> terms, float delta, float tau)
    {
        using var pins = new Pins();
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_double_exp_terms_f32(DoubleExpTermF32.PinSpan(terms, pins), (nuint)terms.Length, delta, tau, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DerivsF32.FromRaw(result);
    }

    /// <summary>Array form of DoubleExpTerms.</summary>
    public static DerivsF32 DoubleExpTerms(DoubleExpTermF32[] terms, float delta, float tau) => DoubleExpTerms((System.ReadOnlySpan<DoubleExpTermF32>)terms, delta, tau);

    /// <summary>Calls rm_helmholtz_spinodal_densities_f32.</summary>
    public static unsafe SpinodalF32 SpinodalDensities(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSpinodalF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_spinodal_densities_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SpinodalF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_p_from_ancillary_f32.</summary>
    public static unsafe SaturationPValuesF32 SaturationPFromAncillary(FluidF32 fluid, System.ReadOnlySpan<AncillaryTermF32> pressure, System.ReadOnlySpan<AncillaryTermF32> liquid, System.ReadOnlySpan<AncillaryTermF32> vapor, float tMin, float p)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationPValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_p_from_ancillary_f32(&raw_fluid, AncillaryTermF32.PinSpan(pressure, pins), (nuint)pressure.Length, AncillaryTermF32.PinSpan(liquid, pins), (nuint)liquid.Length, AncillaryTermF32.PinSpan(vapor, pins), (nuint)vapor.Length, tMin, p, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationPValuesF32.FromRaw(result);
    }

    /// <summary>Array form of SaturationPFromAncillary.</summary>
    public static SaturationPValuesF32 SaturationPFromAncillary(FluidF32 fluid, AncillaryTermF32[] pressure, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float tMin, float p) => SaturationPFromAncillary(fluid, (System.ReadOnlySpan<AncillaryTermF32>)pressure, (System.ReadOnlySpan<AncillaryTermF32>)liquid, (System.ReadOnlySpan<AncillaryTermF32>)vapor, tMin, p);

    /// <summary>Calls rm_helmholtz_critical_point.</summary>
    public static unsafe CriticalPointValues CriticalPoint(Fluid fluid, double t0, double rho0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawCriticalPointValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_critical_point(&raw_fluid, t0, rho0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return CriticalPointValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_t_from_ancillary.</summary>
    public static unsafe SaturationValues SaturationTFromAncillary(Fluid fluid, System.ReadOnlySpan<AncillaryTerm> liquid, System.ReadOnlySpan<AncillaryTerm> vapor, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t_from_ancillary(&raw_fluid, AncillaryTerm.PinSpan(liquid, pins), (nuint)liquid.Length, AncillaryTerm.PinSpan(vapor, pins), (nuint)vapor.Length, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValues.FromRaw(result);
    }

    /// <summary>Array form of SaturationTFromAncillary.</summary>
    public static SaturationValues SaturationTFromAncillary(Fluid fluid, AncillaryTerm[] liquid, AncillaryTerm[] vapor, double t) => SaturationTFromAncillary(fluid, (System.ReadOnlySpan<AncillaryTerm>)liquid, (System.ReadOnlySpan<AncillaryTerm>)vapor, t);

    /// <summary>Calls rm_helmholtz_saturation_t_from_spinodal.</summary>
    public static unsafe SaturationValues SaturationTFromSpinodal(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t_from_spinodal(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_critical_point_f32.</summary>
    public static unsafe CriticalPointValuesF32 CriticalPoint(FluidF32 fluid, float t0, float rho0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawCriticalPointValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_critical_point_f32(&raw_fluid, t0, rho0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return CriticalPointValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_t_from_ancillary_f32.</summary>
    public static unsafe SaturationValuesF32 SaturationTFromAncillary(FluidF32 fluid, System.ReadOnlySpan<AncillaryTermF32> liquid, System.ReadOnlySpan<AncillaryTermF32> vapor, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t_from_ancillary_f32(&raw_fluid, AncillaryTermF32.PinSpan(liquid, pins), (nuint)liquid.Length, AncillaryTermF32.PinSpan(vapor, pins), (nuint)vapor.Length, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValuesF32.FromRaw(result);
    }

    /// <summary>Array form of SaturationTFromAncillary.</summary>
    public static SaturationValuesF32 SaturationTFromAncillary(FluidF32 fluid, AncillaryTermF32[] liquid, AncillaryTermF32[] vapor, float t) => SaturationTFromAncillary(fluid, (System.ReadOnlySpan<AncillaryTermF32>)liquid, (System.ReadOnlySpan<AncillaryTermF32>)vapor, t);

    /// <summary>Calls rm_helmholtz_saturation_t_from_spinodal_f32.</summary>
    public static unsafe SaturationValuesF32 SaturationTFromSpinodal(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_t_from_spinodal_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_state_derived.</summary>
    public static unsafe StateDerivedValues StateDerived(Fluid fluid, double t, double rho)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawStateDerivedValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_state_derived(&raw_fluid, t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return StateDerivedValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_vaporization.</summary>
    public static unsafe VaporizationValues Vaporization(Fluid fluid, double t, double rhoL0, double rhoV0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawVaporizationValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_vaporization(&raw_fluid, t, rhoL0, rhoV0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return VaporizationValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_slopes.</summary>
    public static unsafe SaturationSlopesValues SaturationSlopes(Fluid fluid, double t, double liquid0, double vapor0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationSlopesValues result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_slopes(&raw_fluid, t, liquid0, vapor0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationSlopesValues.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_ph.</summary>
    public static unsafe PxFlash FlashPh(Fluid fluid, double p, double h, double tLo, double tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawPxFlash result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_ph(&raw_fluid, p, h, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return PxFlash.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_ps.</summary>
    public static unsafe PxFlash FlashPs(Fluid fluid, double p, double s, double tLo, double tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawPxFlash result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_ps(&raw_fluid, p, s, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return PxFlash.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_tq.</summary>
    public static unsafe QualityFlash FlashTq(Fluid fluid, double t, double quality, double rhoL0, double vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawQualityFlash result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_tq(&raw_fluid, t, quality, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return QualityFlash.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_pq.</summary>
    public static unsafe QualityFlash FlashPq(Fluid fluid, double p, double quality, double t0, double rhoL0, double vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawQualityFlash result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_pq(&raw_fluid, p, quality, t0, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return QualityFlash.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_trho.</summary>
    public static unsafe DensityFlash FlashTrho(Fluid fluid, double t, double rho, double rhoL0, double vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawDensityFlash result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_trho(&raw_fluid, t, rho, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DensityFlash.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_virial_b_dt.</summary>
    public static unsafe double VirialBDt(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_b_dt(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_joule_thomson_zero_density.</summary>
    public static unsafe double JouleThomsonZeroDensity(Fluid fluid, double t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_joule_thomson_zero_density(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_joule_thomson_inversion_zero_density.</summary>
    public static unsafe double JouleThomsonInversionZeroDensity(Fluid fluid, double tLo, double tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        double result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_joule_thomson_inversion_zero_density(&raw_fluid, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_state_derived_f32.</summary>
    public static unsafe StateDerivedValuesF32 StateDerived(FluidF32 fluid, float t, float rho)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawStateDerivedValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_state_derived_f32(&raw_fluid, t, rho, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return StateDerivedValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_vaporization_f32.</summary>
    public static unsafe VaporizationValuesF32 Vaporization(FluidF32 fluid, float t, float rhoL0, float rhoV0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawVaporizationValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_vaporization_f32(&raw_fluid, t, rhoL0, rhoV0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return VaporizationValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_saturation_slopes_f32.</summary>
    public static unsafe SaturationSlopesValuesF32 SaturationSlopes(FluidF32 fluid, float t, float liquid0, float vapor0)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawSaturationSlopesValuesF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_saturation_slopes_f32(&raw_fluid, t, liquid0, vapor0, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return SaturationSlopesValuesF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_ph_f32.</summary>
    public static unsafe PxFlashF32 FlashPh(FluidF32 fluid, float p, float h, float tLo, float tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawPxFlashF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_ph_f32(&raw_fluid, p, h, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return PxFlashF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_ps_f32.</summary>
    public static unsafe PxFlashF32 FlashPs(FluidF32 fluid, float p, float s, float tLo, float tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawPxFlashF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_ps_f32(&raw_fluid, p, s, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return PxFlashF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_tq_f32.</summary>
    public static unsafe QualityFlashF32 FlashTq(FluidF32 fluid, float t, float quality, float rhoL0, float vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawQualityFlashF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_tq_f32(&raw_fluid, t, quality, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return QualityFlashF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_pq_f32.</summary>
    public static unsafe QualityFlashF32 FlashPq(FluidF32 fluid, float p, float quality, float t0, float rhoL0, float vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawQualityFlashF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_pq_f32(&raw_fluid, p, quality, t0, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return QualityFlashF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_flash_trho_f32.</summary>
    public static unsafe DensityFlashF32 FlashTrho(FluidF32 fluid, float t, float rho, float rhoL0, float vaporStart)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        RawDensityFlashF32 result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_flash_trho_f32(&raw_fluid, t, rho, rhoL0, vaporStart, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return DensityFlashF32.FromRaw(result);
    }

    /// <summary>Calls rm_helmholtz_virial_b_dt_f32.</summary>
    public static unsafe float VirialBDt(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_virial_b_dt_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_joule_thomson_zero_density_f32.</summary>
    public static unsafe float JouleThomsonZeroDensity(FluidF32 fluid, float t)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_joule_thomson_zero_density_f32(&raw_fluid, t, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_joule_thomson_inversion_zero_density_f32.</summary>
    public static unsafe float JouleThomsonInversionZeroDensity(FluidF32 fluid, float tLo, float tHi)
    {
        using var pins = new Pins();
        var raw_fluid = fluid.ToRaw(pins);
        float result = default;
        var detail = default(RawErrorDetail);
        var code = Native.rm_helmholtz_joule_thomson_inversion_zero_density_f32(&raw_fluid, tLo, tHi, &result, &detail);
        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        return result;
    }

    /// <summary>Calls rm_helmholtz_reducing_gerg.</summary>
    public static unsafe Reducing ReducingGerg(System.ReadOnlySpan<double> x, System.ReadOnlySpan<PureCritical> pure, System.ReadOnlySpan<GergPair> pairs, System.Span<double> dtDx, System.Span<double> drhoDx)
    {
        using var pins = new Pins();
        CheckLength(pure.Length, x.Length, nameof(pure));
        CheckLength(dtDx.Length, x.Length, nameof(dtDx));
        CheckLength(drhoDx.Length, x.Length, nameof(drhoDx));
        RawReducing result = default;
        var detail = default(RawErrorDetail);
        fixed (double* p_dtDx = dtDx)
        {
            fixed (double* p_drhoDx = drhoDx)
            {
                var code = Native.rm_helmholtz_reducing_gerg(Pins.Copy(x, pins), PureCritical.PinSpan(pure, pins), (nuint)x.Length, GergPair.PinSpan(pairs, pins), (nuint)pairs.Length, p_dtDx, p_drhoDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return Reducing.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of ReducingGerg.</summary>
    public static Reducing ReducingGerg(double[] x, PureCritical[] pure, GergPair[] pairs, double[] dtDx, double[] drhoDx) => ReducingGerg((System.ReadOnlySpan<double>)x, (System.ReadOnlySpan<PureCritical>)pure, (System.ReadOnlySpan<GergPair>)pairs, (System.Span<double>)dtDx, (System.Span<double>)drhoDx);

    /// <summary>Calls rm_helmholtz_reducing_gerg_f32.</summary>
    public static unsafe ReducingF32 ReducingGerg(System.ReadOnlySpan<float> x, System.ReadOnlySpan<PureCriticalF32> pure, System.ReadOnlySpan<GergPairF32> pairs, System.Span<float> dtDx, System.Span<float> drhoDx)
    {
        using var pins = new Pins();
        CheckLength(pure.Length, x.Length, nameof(pure));
        CheckLength(dtDx.Length, x.Length, nameof(dtDx));
        CheckLength(drhoDx.Length, x.Length, nameof(drhoDx));
        RawReducingF32 result = default;
        var detail = default(RawErrorDetail);
        fixed (float* p_dtDx = dtDx)
        {
            fixed (float* p_drhoDx = drhoDx)
            {
                var code = Native.rm_helmholtz_reducing_gerg_f32(Pins.Copy(x, pins), PureCriticalF32.PinSpan(pure, pins), (nuint)x.Length, GergPairF32.PinSpan(pairs, pins), (nuint)pairs.Length, p_dtDx, p_drhoDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return ReducingF32.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of ReducingGerg.</summary>
    public static ReducingF32 ReducingGerg(float[] x, PureCriticalF32[] pure, GergPairF32[] pairs, float[] dtDx, float[] drhoDx) => ReducingGerg((System.ReadOnlySpan<float>)x, (System.ReadOnlySpan<PureCriticalF32>)pure, (System.ReadOnlySpan<GergPairF32>)pairs, (System.Span<float>)dtDx, (System.Span<float>)drhoDx);

    /// <summary>Calls rm_helmholtz_reducing_lj.</summary>
    public static unsafe Reducing ReducingLj(System.ReadOnlySpan<double> x, System.ReadOnlySpan<PureCritical> pure, System.ReadOnlySpan<LjPair> pairs, System.Span<double> dtDx, System.Span<double> drhoDx)
    {
        using var pins = new Pins();
        CheckLength(pure.Length, x.Length, nameof(pure));
        CheckLength(dtDx.Length, x.Length, nameof(dtDx));
        CheckLength(drhoDx.Length, x.Length, nameof(drhoDx));
        RawReducing result = default;
        var detail = default(RawErrorDetail);
        fixed (double* p_dtDx = dtDx)
        {
            fixed (double* p_drhoDx = drhoDx)
            {
                var code = Native.rm_helmholtz_reducing_lj(Pins.Copy(x, pins), PureCritical.PinSpan(pure, pins), (nuint)x.Length, LjPair.PinSpan(pairs, pins), (nuint)pairs.Length, p_dtDx, p_drhoDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return Reducing.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of ReducingLj.</summary>
    public static Reducing ReducingLj(double[] x, PureCritical[] pure, LjPair[] pairs, double[] dtDx, double[] drhoDx) => ReducingLj((System.ReadOnlySpan<double>)x, (System.ReadOnlySpan<PureCritical>)pure, (System.ReadOnlySpan<LjPair>)pairs, (System.Span<double>)dtDx, (System.Span<double>)drhoDx);

    /// <summary>Calls rm_helmholtz_reducing_lj_f32.</summary>
    public static unsafe ReducingF32 ReducingLj(System.ReadOnlySpan<float> x, System.ReadOnlySpan<PureCriticalF32> pure, System.ReadOnlySpan<LjPairF32> pairs, System.Span<float> dtDx, System.Span<float> drhoDx)
    {
        using var pins = new Pins();
        CheckLength(pure.Length, x.Length, nameof(pure));
        CheckLength(dtDx.Length, x.Length, nameof(dtDx));
        CheckLength(drhoDx.Length, x.Length, nameof(drhoDx));
        RawReducingF32 result = default;
        var detail = default(RawErrorDetail);
        fixed (float* p_dtDx = dtDx)
        {
            fixed (float* p_drhoDx = drhoDx)
            {
                var code = Native.rm_helmholtz_reducing_lj_f32(Pins.Copy(x, pins), PureCriticalF32.PinSpan(pure, pins), (nuint)x.Length, LjPairF32.PinSpan(pairs, pins), (nuint)pairs.Length, p_dtDx, p_drhoDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return ReducingF32.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of ReducingLj.</summary>
    public static ReducingF32 ReducingLj(float[] x, PureCriticalF32[] pure, LjPairF32[] pairs, float[] dtDx, float[] drhoDx) => ReducingLj((System.ReadOnlySpan<float>)x, (System.ReadOnlySpan<PureCriticalF32>)pure, (System.ReadOnlySpan<LjPairF32>)pairs, (System.Span<float>)dtDx, (System.Span<float>)drhoDx);

    /// <summary>Calls rm_helmholtz_mixture_alpha.</summary>
    public static unsafe MixtureValues MixtureAlpha(System.ReadOnlySpan<double> x, System.ReadOnlySpan<Component> components, Reducing reducing, double delta, double tau, System.Span<double> idealDx, System.Span<double> residualDx)
    {
        using var pins = new Pins();
        CheckLength(components.Length, x.Length, nameof(components));
        var raw_reducing = reducing.ToRaw(pins);
        CheckLength(idealDx.Length, x.Length, nameof(idealDx));
        CheckLength(residualDx.Length, x.Length, nameof(residualDx));
        RawMixtureValues result = default;
        var detail = default(RawErrorDetail);
        fixed (double* p_idealDx = idealDx)
        {
            fixed (double* p_residualDx = residualDx)
            {
                var code = Native.rm_helmholtz_mixture_alpha(Pins.Copy(x, pins), Component.PinSpan(components, pins), (nuint)x.Length, &raw_reducing, delta, tau, p_idealDx, p_residualDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return MixtureValues.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of MixtureAlpha.</summary>
    public static MixtureValues MixtureAlpha(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx) => MixtureAlpha((System.ReadOnlySpan<double>)x, (System.ReadOnlySpan<Component>)components, reducing, delta, tau, (System.Span<double>)idealDx, (System.Span<double>)residualDx);

    /// <summary>Calls rm_helmholtz_mixture_alpha_f32.</summary>
    public static unsafe MixtureValuesF32 MixtureAlpha(System.ReadOnlySpan<float> x, System.ReadOnlySpan<ComponentF32> components, ReducingF32 reducing, float delta, float tau, System.Span<float> idealDx, System.Span<float> residualDx)
    {
        using var pins = new Pins();
        CheckLength(components.Length, x.Length, nameof(components));
        var raw_reducing = reducing.ToRaw(pins);
        CheckLength(idealDx.Length, x.Length, nameof(idealDx));
        CheckLength(residualDx.Length, x.Length, nameof(residualDx));
        RawMixtureValuesF32 result = default;
        var detail = default(RawErrorDetail);
        fixed (float* p_idealDx = idealDx)
        {
            fixed (float* p_residualDx = residualDx)
            {
                var code = Native.rm_helmholtz_mixture_alpha_f32(Pins.Copy(x, pins), ComponentF32.PinSpan(components, pins), (nuint)x.Length, &raw_reducing, delta, tau, p_idealDx, p_residualDx, &result, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return MixtureValuesF32.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of MixtureAlpha.</summary>
    public static MixtureValuesF32 MixtureAlpha(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx) => MixtureAlpha((System.ReadOnlySpan<float>)x, (System.ReadOnlySpan<ComponentF32>)components, reducing, delta, tau, (System.Span<float>)idealDx, (System.Span<float>)residualDx);

    /// <summary>Calls rm_helmholtz_departure.</summary>
    public static unsafe Derivs Departure(System.ReadOnlySpan<double> x, System.ReadOnlySpan<DeparturePair> pairs, double delta, double tau, System.Span<double> dx)
    {
        using var pins = new Pins();
        CheckLength(dx.Length, x.Length, nameof(dx));
        RawDerivs result = default;
        var detail = default(RawErrorDetail);
        fixed (double* p_dx = dx)
        {
            var code = Native.rm_helmholtz_departure(Pins.Copy(x, pins), (nuint)x.Length, DeparturePair.PinSpan(pairs, pins), (nuint)pairs.Length, delta, tau, p_dx, &result, &detail);
            if (code != 0)
            {
                throw HelmholtzException.FromRaw(code, detail);
            }

            return Derivs.FromRaw(result);
        }
    }

    /// <summary>Array form of Departure.</summary>
    public static Derivs Departure(double[] x, DeparturePair[] pairs, double delta, double tau, double[] dx) => Departure((System.ReadOnlySpan<double>)x, (System.ReadOnlySpan<DeparturePair>)pairs, delta, tau, (System.Span<double>)dx);

    /// <summary>Calls rm_helmholtz_departure_f32.</summary>
    public static unsafe DerivsF32 Departure(System.ReadOnlySpan<float> x, System.ReadOnlySpan<DeparturePairF32> pairs, float delta, float tau, System.Span<float> dx)
    {
        using var pins = new Pins();
        CheckLength(dx.Length, x.Length, nameof(dx));
        RawDerivsF32 result = default;
        var detail = default(RawErrorDetail);
        fixed (float* p_dx = dx)
        {
            var code = Native.rm_helmholtz_departure_f32(Pins.Copy(x, pins), (nuint)x.Length, DeparturePairF32.PinSpan(pairs, pins), (nuint)pairs.Length, delta, tau, p_dx, &result, &detail);
            if (code != 0)
            {
                throw HelmholtzException.FromRaw(code, detail);
            }

            return DerivsF32.FromRaw(result);
        }
    }

    /// <summary>Array form of Departure.</summary>
    public static DerivsF32 Departure(float[] x, DeparturePairF32[] pairs, float delta, float tau, float[] dx) => Departure((System.ReadOnlySpan<float>)x, (System.ReadOnlySpan<DeparturePairF32>)pairs, delta, tau, (System.Span<float>)dx);

    /// <summary>Calls rm_helmholtz_mixture_alpha_departure.</summary>
    public static unsafe MixtureValues MixtureAlphaDeparture(System.ReadOnlySpan<double> x, System.ReadOnlySpan<Component> components, Reducing reducing, double delta, double tau, System.Span<double> idealDx, System.Span<double> residualDx, System.ReadOnlySpan<DeparturePair> pairs)
    {
        using var pins = new Pins();
        CheckLength(components.Length, x.Length, nameof(components));
        var raw_reducing = reducing.ToRaw(pins);
        CheckLength(idealDx.Length, x.Length, nameof(idealDx));
        CheckLength(residualDx.Length, x.Length, nameof(residualDx));
        RawMixtureValues result = default;
        var detail = default(RawErrorDetail);
        fixed (double* p_idealDx = idealDx)
        {
            fixed (double* p_residualDx = residualDx)
            {
                var code = Native.rm_helmholtz_mixture_alpha_departure(Pins.Copy(x, pins), Component.PinSpan(components, pins), (nuint)x.Length, &raw_reducing, delta, tau, p_idealDx, p_residualDx, &result, DeparturePair.PinSpan(pairs, pins), (nuint)pairs.Length, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return MixtureValues.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of MixtureAlphaDeparture.</summary>
    public static MixtureValues MixtureAlphaDeparture(double[] x, Component[] components, Reducing reducing, double delta, double tau, double[] idealDx, double[] residualDx, DeparturePair[] pairs) => MixtureAlphaDeparture((System.ReadOnlySpan<double>)x, (System.ReadOnlySpan<Component>)components, reducing, delta, tau, (System.Span<double>)idealDx, (System.Span<double>)residualDx, (System.ReadOnlySpan<DeparturePair>)pairs);

    /// <summary>Calls rm_helmholtz_mixture_alpha_departure_f32.</summary>
    public static unsafe MixtureValuesF32 MixtureAlphaDeparture(System.ReadOnlySpan<float> x, System.ReadOnlySpan<ComponentF32> components, ReducingF32 reducing, float delta, float tau, System.Span<float> idealDx, System.Span<float> residualDx, System.ReadOnlySpan<DeparturePairF32> pairs)
    {
        using var pins = new Pins();
        CheckLength(components.Length, x.Length, nameof(components));
        var raw_reducing = reducing.ToRaw(pins);
        CheckLength(idealDx.Length, x.Length, nameof(idealDx));
        CheckLength(residualDx.Length, x.Length, nameof(residualDx));
        RawMixtureValuesF32 result = default;
        var detail = default(RawErrorDetail);
        fixed (float* p_idealDx = idealDx)
        {
            fixed (float* p_residualDx = residualDx)
            {
                var code = Native.rm_helmholtz_mixture_alpha_departure_f32(Pins.Copy(x, pins), ComponentF32.PinSpan(components, pins), (nuint)x.Length, &raw_reducing, delta, tau, p_idealDx, p_residualDx, &result, DeparturePairF32.PinSpan(pairs, pins), (nuint)pairs.Length, &detail);
                if (code != 0)
                {
                    throw HelmholtzException.FromRaw(code, detail);
                }

                return MixtureValuesF32.FromRaw(result);
            }
        }
    }

    /// <summary>Array form of MixtureAlphaDeparture.</summary>
    public static MixtureValuesF32 MixtureAlphaDeparture(float[] x, ComponentF32[] components, ReducingF32 reducing, float delta, float tau, float[] idealDx, float[] residualDx, DeparturePairF32[] pairs) => MixtureAlphaDeparture((System.ReadOnlySpan<float>)x, (System.ReadOnlySpan<ComponentF32>)components, reducing, delta, tau, (System.Span<float>)idealDx, (System.Span<float>)residualDx, (System.ReadOnlySpan<DeparturePairF32>)pairs);
}
