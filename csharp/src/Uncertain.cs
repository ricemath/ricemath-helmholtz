#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

public static partial class Helmholtz
{
    private static readonly string[] TNames = ["t"];
    private static readonly string[] TRhoNames = ["t", "rho"];
    private static readonly string[] ViscosityNames = ["t", "rho", "drho_dp", "drho_dp_ref"];
    private static readonly string[] ConductivityNames = ["t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"];

    private unsafe delegate int Call(RawAncillaryTerm* terms, double* value, double* stdDev, double* correlation, RawMeasuredOut* result, double* grad, RawErrorDetail* detail);

    /// <summary>Calls ancillary_pressure with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryPressure(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, Measured t) =>
        AncillaryPressurePropagate(terms, tCrit, pCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_pressure with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryPressurePropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_pressure_propagate(a, (nuint)count, tCrit, pCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls ancillary_pressure_dt with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryPressureDt(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, Measured t) =>
        AncillaryPressureDtPropagate(terms, tCrit, pCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_pressure_dt with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryPressureDtPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_pressure_dt_propagate(a, (nuint)count, tCrit, pCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls ancillary_liquid_density with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryLiquidDensity(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, Measured t) =>
        AncillaryLiquidDensityPropagate(terms, tCrit, rhoCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_liquid_density with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryLiquidDensityPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_liquid_density_propagate(a, (nuint)count, tCrit, rhoCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls ancillary_liquid_density_dt with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryLiquidDensityDt(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, Measured t) =>
        AncillaryLiquidDensityDtPropagate(terms, tCrit, rhoCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_liquid_density_dt with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryLiquidDensityDtPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_liquid_density_dt_propagate(a, (nuint)count, tCrit, rhoCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls ancillary_vapor_density with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryVaporDensity(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, Measured t) =>
        AncillaryVaporDensityPropagate(terms, tCrit, rhoCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_vapor_density with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryVaporDensityPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_vapor_density_propagate(a, (nuint)count, tCrit, rhoCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls ancillary_vapor_density_dt with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult AncillaryVaporDensityDt(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, Measured t) =>
        AncillaryVaporDensityDtPropagate(terms, tCrit, rhoCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls ancillary_vapor_density_dt with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult AncillaryVaporDensityDtPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double rhoCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_ancillary_vapor_density_dt_propagate(a, (nuint)count, tCrit, rhoCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls surface_tension with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult SurfaceTension(ReadOnlySpan<AncillaryTerm> terms, double tCrit, Measured t) =>
        SurfaceTensionPropagate(terms, tCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls surface_tension with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult SurfaceTensionPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_surface_tension_propagate(a, (nuint)count, tCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls surface_tension_dt with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult SurfaceTensionDt(ReadOnlySpan<AncillaryTerm> terms, double tCrit, Measured t) =>
        SurfaceTensionDtPropagate(terms, tCrit, [t.Value], [t.StdDev], default);

    /// <summary>Calls surface_tension_dt with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult SurfaceTensionDtPropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        var count = terms.Length;
        return Run(TNames, terms, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_surface_tension_dt_propagate(a, (nuint)count, tCrit, v, s, c, r, g, d));
    }

    /// <summary>Calls water_viscosity with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult WaterViscosity(Measured t, Measured rho) =>
        WaterViscosityPropagate([t.Value, rho.Value], [t.StdDev, rho.StdDev], default);

    /// <summary>Calls water_viscosity with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult WaterViscosityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(TRhoNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_water_viscosity_propagate(v, s, c, r, g, d));
    }

    /// <summary>Calls water_conductivity with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult WaterConductivity(Measured t, Measured rho) =>
        WaterConductivityPropagate([t.Value, rho.Value], [t.StdDev, rho.StdDev], default);

    /// <summary>Calls water_conductivity with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult WaterConductivityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(TRhoNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_water_conductivity_propagate(v, s, c, r, g, d));
    }

    /// <summary>Calls water_viscosity_enhanced with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult WaterViscosityEnhanced(Measured t, Measured rho, Measured drhoDp, Measured drhoDpRef) =>
        WaterViscosityEnhancedPropagate([t.Value, rho.Value, drhoDp.Value, drhoDpRef.Value], [t.StdDev, rho.StdDev, drhoDp.StdDev, drhoDpRef.StdDev], default);

    /// <summary>Calls water_viscosity_enhanced with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult WaterViscosityEnhancedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(ViscosityNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_water_viscosity_enhanced_propagate(v, s, c, r, g, d));
    }

    /// <summary>Calls water_conductivity_enhanced with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult WaterConductivityEnhanced(Measured t, Measured rho, WaterConductivityCriticalMeasured critical) =>
        WaterConductivityEnhancedPropagate([t.Value, rho.Value, critical.Cp.Value, critical.Cv.Value, critical.Viscosity.Value, critical.DrhoDp.Value, critical.DrhoDpRef.Value], [t.StdDev, rho.StdDev, critical.Cp.StdDev, critical.Cv.StdDev, critical.Viscosity.StdDev, critical.DrhoDp.StdDev, critical.DrhoDpRef.StdDev], default);

    /// <summary>Calls water_conductivity_enhanced with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult WaterConductivityEnhancedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(ConductivityNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_water_conductivity_enhanced_propagate(v, s, c, r, g, d));
    }

    /// <summary>Calls sublimation_pressure with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult SublimationPressure(Measured t) =>
        SublimationPressurePropagate([t.Value], [t.StdDev], default);

    /// <summary>Calls sublimation_pressure with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult SublimationPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(TNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_sublimation_pressure_propagate(v, s, c, r, g, d));
    }

    /// <summary>Calls melting_pressure with measured inputs. The inputs are in the order of the plain method.</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static MeasuredResult MeltingPressure(int ice, Measured t) =>
        MeltingPressurePropagate(ice, [t.Value], [t.StdDev], default);

    /// <summary>Calls melting_pressure with spans of values and standard deviations and a row-major correlation matrix (empty: identity).</summary>
    /// <returns>The result with its standard deviation, gradient and warnings.</returns>
    public static unsafe MeasuredResult MeltingPressurePropagate(int ice, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        return Run(TNames, default, value, stdDev, correlation, (a, v, s, c, r, g, d) => Native.rm_helmholtz_melting_pressure_propagate(ice, v, s, c, r, g, d));
    }

    private static unsafe MeasuredResult Run(string[] names, ReadOnlySpan<AncillaryTerm> terms, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation, Call call)
    {
        var n = names.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException("value and stdDev must have " + n + " entries, in the order of the plain method.");
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new ArgumentException("correlation must be empty or have " + n * n + " entries.", nameof(correlation));
        }

        using var pins = new Pins();
        var gradient = new double[n];
        RawMeasuredOut result = default;
        var detail = default(RawErrorDetail);
        int code;
        fixed (double* grad = gradient)
        {
            code = call(
                AncillaryTerm.PinSpan(terms, pins),
                Pins.Copy(value, pins),
                Pins.Copy(stdDev, pins),
                Pins.CopyOrNull(correlation.ToArray(), pins),
                &result,
                grad,
                &detail);
        }

        if (code != 0)
        {
            throw HelmholtzException.FromRaw(code, detail);
        }

        var kind = result.note & 255;
        var position = (result.note >> 8) - 1;
        var warnings = new List<string>();
        if (kind == 2)
        {
            var reason = Marshal.PtrToStringUTF8(Native.rm_helmholtz_note_text(result.note)) ?? "unavailable";
            throw HelmholtzException.Create(ErrorKind.Unavailable, position >= 0 && position < n ? position : null, "value", reason);
        }

        if (kind == 1)
        {
            warnings.Add(position >= 0 && position < n
                ? "near_limit: " + names[position] + " is within 2 standard deviations of its limit"
                : "near_limit: the formula changes within 2 standard deviations (corner)");
        }

        return new MeasuredResult(result.value, result.std_dev, gradient, warnings, null);
    }
}
