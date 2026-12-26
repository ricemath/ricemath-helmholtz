#nullable enable
using System.Globalization;

namespace RiceMath.Helmholtz;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: the standard deviation is zero.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    /// <param name="name">The name of the input, for the message.</param>
    public void Check(string name = "x")
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw HelmholtzException.Create(ErrorKind.BadStdDev, null, "std_dev", "std_dev of " + name + " must be finite and not negative");
        }
    }
}

/// <summary>The five critical-region inputs of the enhanced conductivity, as measured numbers.</summary>
/// <param name="Cp">Isobaric heat capacity.</param>
/// <param name="Cv">Isochoric heat capacity.</param>
/// <param name="Viscosity">Viscosity.</param>
/// <param name="DrhoDp">Derivative of density by pressure.</param>
/// <param name="DrhoDpRef">The same derivative at the reference temperature.</param>
public readonly record struct WaterConductivityCriticalMeasured(Measured Cp, Measured Cv, Measured Viscosity, Measured DrhoDp, Measured DrhoDpRef);

/// <summary>The result of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailableReason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        UnavailableReason = unavailableReason;
    }

    /// <summary>Gets the value. It has the bits of the plain result. It throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation of the value. It throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>Gets the gradient: the partial derivative of the output by each measured input, in call order.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example near_limit with the name of the input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason when the output is unavailable, else null.</summary>
    public string? UnavailableReason { get; }

    /// <summary>Gets a value that tells whether the output can be read.</summary>
    public bool IsAvailable => UnavailableReason is null;

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        var c = CultureInfo.InvariantCulture;
        var text = IsAvailable
            ? value.ToString("G12", c) + " +/- " + stdDev.ToString("G12", c)
            : "unavailable: " + UnavailableReason;
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private HelmholtzException Unavailable() => HelmholtzException.Create(ErrorKind.Unavailable, null, "value", UnavailableReason ?? "unavailable");
}
