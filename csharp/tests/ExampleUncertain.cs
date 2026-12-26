using System.Globalization;
using RiceMath.Helmholtz;

namespace Tests;

public static class ExampleUncertain
{
    public static void Main()
    {
        var c = CultureInfo.InvariantCulture;
        var plain = Helmholtz.WaterViscosity(298.15, 998.0);
        Console.WriteLine("plain viscosity = " + plain.ToString("G12", c) + " Pa s");
        var result = Helmholtz.WaterViscosity(new Measured(298.15, 0.1), new Measured(998.0, 0.5));
        Console.WriteLine("uncertain viscosity = " + result.Value.ToString("G12", c) + " +/- " + result.StdDev.ToString("G6", c) + " Pa s");
        var edge = Helmholtz.SublimationPressure(new Measured(50.5, 1.0));
        Console.WriteLine("near the limit: " + edge);
    }
}
