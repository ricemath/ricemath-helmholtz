#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

public static partial class Helmholtz
{
    private static readonly string[] TName = ["t"];
    private static readonly string[] TRhoNames = ["t", "rho"];
    private static readonly string[] ViscosityNames = ["t", "rho", "drho_dp", "drho_dp_ref"];
    private static readonly string[] ConductivityNames = ["t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"];

    private unsafe delegate int Call(double* value, double* stdDev, double* correlation, RawMeasuredOut* result, double* grad, RawErrorDetail* detail);

    /// <summary>Calls the plain function with measured inputs. It is the same name as the plain method.</summary>
    /// <param name="terms">The terms.</param>
    /// <param name="tCrit">The exact critical temperature.</param>
    /// <param name="pCrit">The exact critical pressure.</param>
    /// <param name="t">The measured temperature.</param>
    /// <returns>The result with its standard deviation.</returns>
    public static MeasuredResult AncillaryPressure(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, Measured t) =>
        AncillaryPressurePropagate(terms, tCrit, pCrit, Own(t), Sd(t), default);

    /// <summary>Calls the C function with the arrays of values, deviations and a correlation matrix.</summary>
    /// <param name="terms">The terms.</param>
    /// <param name="tCrit">The exact critical temperature.</param>
    /// <param name="pCrit">The exact critical pressure.</param>
    /// <param name="value">The input values.</param>
    /// <param name="stdDev">The input standard deviations.</param>
    /// <param name="correlation">The row-major correlation matrix, or empty for the identity.</param>
    /// <returns>The result.</returns>
    public static MeasuredResult AncillaryPressurePropagate(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation) =>
        Run(TName, value, stdDev, correlation, terms.ToArray(), (a, v, s, c, o, g, d) => Native.rm_helmholtz_ancillary_pressure_propagate(a, (nuint)terms.Length, tCrit, pCrit, v, s, c, o, g, d));

    /// <summary>Calls the plain function with measured inputs.</summary>
    /// <param name="terms">The terms.</param>
    /// <param name="tCrit">The exact critical temperature.</param>
    /// <param name="pCrit">The exact critical pressure.</param>
    /// <param name="t">The measured temperature.</param>
    /// <returns>The result with its standard deviation.</returns>
    public static MeasuredResult AncillaryPressureDt(ReadOnlySpan<AncillaryTerm> terms, double tCrit, double pCrit, Measured t) =>
        AncillaryPressureDtPropagate(terms, tCrit, pCrit, Own(t), Sd(t), default);
}
