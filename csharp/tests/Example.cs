using System.Globalization;
using RiceMath.Helmholtz;

namespace Tests;

public static class Example
{
    public static void Main()
    {
        var c = CultureInfo.InvariantCulture;
        Console.WriteLine("viscosity = " + Helmholtz.WaterViscosity(298.15, 998.0).ToString("G12", c) + " Pa s");
        Console.WriteLine("conductivity = " + Helmholtz.WaterConductivity(298.15, 998.0).ToString("G12", c) + " W/(m K)");
        Console.WriteLine("melting pressure = " + Helmholtz.MeltingPressure(0, 260.0).ToString("G12", c) + " Pa");
        var range = Helmholtz.MeltingRange(0);
        Console.WriteLine("melting range = " + range.Lo.ToString("G12", c) + " to " + range.Hi.ToString("G12", c) + " K");
        try
        {
            Helmholtz.WaterViscosity(-1.0, 998.0);
        }
        catch (HelmholtzException error)
        {
            Console.WriteLine("error kind = " + error.Kind + ", field = " + error.Field);
        }
    }
}
