using System.Globalization;
using RiceMath.Helmholtz;

namespace Tests;

/// <summary>Tests of the overloads for measured numbers.</summary>
public static class UncertainTests
{
    private static readonly AncillaryTerm[] Terms = [new(-4.0, 1.5), new(1.25, 2.5), new(0.75, 1.75)];

    private static readonly string[] IceNames = ["Ih", "III", "V", "VI", "VII"];

    public static void Run()
    {
        PlainCallsStayUnambiguous();
        Replay();
        ExactInputGivesZero();
        NearLimitWarns();
        BadStdDevIsAnError();
        NominalOutOfRangeIsPlainError();
        CorrelationChangesTheResult();
    }

    // Given plain calls with double and float arguments, when they are compiled and run, then they compile without a cast and give the plain result.
    private static void PlainCallsStayUnambiguous()
    {
        double d = Helmholtz.WaterViscosity(298.15, 998.0);
        float f = Helmholtz.WaterViscosity(298.15f, 998.0f);
        double dm = Helmholtz.MeltingPressure(0, 260.0);
        float fm = Helmholtz.MeltingPressure(0, 260.0f);
        double da = Helmholtz.AncillaryPressure(Terms, 250.0, 2.0e6, 200.0);
        Check(d > 0 && f > 0 && dm != 0 && fm != 0 && da > 0, "plain calls " + d + " " + f + " " + dm + " " + fm + " " + da);
        var u = Helmholtz.WaterViscosity(new Measured(298.15, 0.1), new Measured(998.0, 0.5));
        Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(d), "the uncertain value has the plain bits");
    }

    // Given the reference table, when the overloads run, then Value, StdDev and the gradient agree with it.
    private static void Replay()
    {
        var hits = 0;
        foreach (var line in File.ReadLines("tests/data/uncertain_reference.tsv"))
        {
            var f = line.Split('\t');
            if (f[0] is not ("anc" or "wat"))
            {
                continue;
            }

            var c = CultureInfo.InvariantCulture;
            var t = double.Parse(f[2], c);
            var u = double.Parse(f[3], c);
            var grad = double.Parse(f[4], c);
            var sd = double.Parse(f[5], c);
            var m = new Measured(t, u);
            var (plain, result) = f[1] switch
            {
                "ancillary_pressure" => (Helmholtz.AncillaryPressure(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryPressure(Terms, 250.0, 2.0e6, m)),
                "ancillary_pressure_dt" => (Helmholtz.AncillaryPressureDt(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryPressureDt(Terms, 250.0, 2.0e6, m)),
                "ancillary_liquid_density" => (Helmholtz.AncillaryLiquidDensity(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryLiquidDensity(Terms, 250.0, 2.0e6, m)),
                "ancillary_liquid_density_dt" => (Helmholtz.AncillaryLiquidDensityDt(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryLiquidDensityDt(Terms, 250.0, 2.0e6, m)),
                "ancillary_vapor_density" => (Helmholtz.AncillaryVaporDensity(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryVaporDensity(Terms, 250.0, 2.0e6, m)),
                "ancillary_vapor_density_dt" => (Helmholtz.AncillaryVaporDensityDt(Terms, 250.0, 2.0e6, t), Helmholtz.AncillaryVaporDensityDt(Terms, 250.0, 2.0e6, m)),
                "surface_tension" => (Helmholtz.SurfaceTension(Terms, 250.0, t), Helmholtz.SurfaceTension(Terms, 250.0, m)),
                "surface_tension_dt" => (Helmholtz.SurfaceTensionDt(Terms, 250.0, t), Helmholtz.SurfaceTensionDt(Terms, 250.0, m)),
                "sublimation_pressure" => (Helmholtz.SublimationPressure(t), Helmholtz.SublimationPressure(m)),
                _ => IceRow(f[1], t, m),
            };
            Check(BitConverter.DoubleToInt64Bits(plain) == BitConverter.DoubleToInt64Bits(result.Value), line + ": value bits");
            Near(result.StdDev, sd, line + ": std_dev");
            Near(result.Gradient[0], grad, line + ": gradient");
            hits++;
        }

        Check(hits >= 70, "reference rows: " + hits);
    }

    private static (double Plain, MeasuredResult Result) IceRow(string name, double t, Measured m)
    {
        var ice = Array.IndexOf(IceNames, name["melting_pressure_".Length..]);
        Check(ice >= 0, "unknown reference name " + name);
        return (Helmholtz.MeltingPressure(ice, t), Helmholtz.MeltingPressure(ice, m));
    }

    // Given exact inputs, when the overload runs, then std_dev is 0 and there is no warning.
    private static void ExactInputGivesZero()
    {
        var r = Helmholtz.WaterConductivity(Measured.Exact(298.15), Measured.Exact(998.0));
        Check(r.StdDev == 0.0 && r.Warnings.Count == 0 && r.IsAvailable, "exact input");
        var e = Helmholtz.WaterConductivityEnhanced(Measured.Exact(298.15), Measured.Exact(998.0), new WaterConductivityCriticalMeasured(Measured.Exact(4180), Measured.Exact(4130), Measured.Exact(0.001), Measured.Exact(1e-7), Measured.Exact(1e-7)));
        Check(e.StdDev == 0.0 && e.Gradient.Count == 7, "exact enhanced input");
    }

    // Given a nominal value 2 deviations from the limit, when the overload runs, then the full result has a warning that names the input.
    private static void NearLimitWarns()
    {
        var r = Helmholtz.SublimationPressure(new Measured(50.5, 1.0));
        Check(r.Warnings.Count == 1 && r.Warnings[0].Contains("near_limit: t", StringComparison.Ordinal), "warning names t");
        Check(r.ToString().Contains("near_limit", StringComparison.Ordinal) && r.StdDev > 0.0, "ToString shows the warning");
    }

    // Given a negative, infinite or NaN std_dev, when the overload runs, then the exception names std_dev.
    private static void BadStdDevIsAnError()
    {
        foreach (var bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var e = Assert.Throws(() => Helmholtz.SublimationPressure(new Measured(150.0, bad)));
            Check(e.Kind == ErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev " + bad + ": " + e.Message);
            var c = Assert.Throws(() => new Measured(150.0, bad).Check("t"));
            Check(c.Kind == ErrorKind.BadStdDev, "Measured.Check");
        }
    }

    // Given a nominal value out of range, when the overload runs, then it is the plain error.
    private static void NominalOutOfRangeIsPlainError()
    {
        var plain = Assert.Throws(() => Helmholtz.SublimationPressure(300.0));
        var e = Assert.Throws(() => Helmholtz.SublimationPressure(new Measured(300.0, 0.1)));
        Check(e.Kind == plain.Kind && e.Kind != ErrorKind.BadStdDev, "plain error kind");
    }

    // Given a correlation matrix, when Propagate runs, then the identity matches the plain overload and full correlation differs.
    private static void CorrelationChangesTheResult()
    {
        double[] value = [298.15, 998.0];
        double[] sd = [0.5, 5.0];
        var none = Helmholtz.WaterViscosityPropagate(value, sd, default);
        var identity = Helmholtz.WaterViscosityPropagate(value, sd, [1.0, 0.0, 0.0, 1.0]);
        var linked = Helmholtz.WaterViscosityPropagate(value, sd, [1.0, 1.0, 1.0, 1.0]);
        Check(none.StdDev == identity.StdDev, "identity matrix");
        Check(linked.StdDev != none.StdDev, "linked inputs differ");
        var bad = Assert.Throws(() => Helmholtz.WaterViscosityPropagate(value, sd, [1.0, 2.0, 2.0, 1.0]));
        Check(bad.Kind == ErrorKind.BadCorrelation, "bad correlation");
    }

    private static void Near(double found, double expected, string message) =>
        Check(Math.Abs(found - expected) <= 1e-9 * Math.Abs(expected), message + ": " + found + " vs " + expected);

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static class Assert
    {
        public static HelmholtzException Throws(Action action)
        {
            try
            {
                action();
            }
            catch (HelmholtzException e)
            {
                return e;
            }

            throw new InvalidOperationException("no exception");
        }
    }
}
