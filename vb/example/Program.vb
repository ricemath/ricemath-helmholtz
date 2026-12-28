Imports System
Imports System.Globalization
Imports RiceMath.Helmholtz

Namespace Example
    Public Module Program
        Public Sub Main()
            Dim c = CultureInfo.InvariantCulture
            Console.WriteLine("viscosity = " & Helmholtz.WaterViscosity(298.15, 998.0).ToString("G12", c) & " Pa s")
            Console.WriteLine("conductivity = " & Helmholtz.WaterConductivity(298.15, 998.0).ToString("G12", c) & " W/(m K)")
            Console.WriteLine("melting pressure = " & Helmholtz.MeltingPressure(0, 260.0).ToString("G12", c) & " Pa")
            Dim range = Helmholtz.MeltingRange(0)
            Console.WriteLine("melting range = " & range.Lo.ToString("G12", c) & " to " & range.Hi.ToString("G12", c) & " K")
            Dim result = Helmholtz.WaterViscosity(New Measured(298.15, 0.1), New Measured(998.0, 0.5))
            Console.WriteLine("uncertain viscosity = " & result.Value.ToString("G12", c) & " +/- " & result.StdDev.ToString("G6", c) & " Pa s")
            Try
                Helmholtz.WaterViscosity(-1.0, 998.0)
            Catch failure As HelmholtzException
                Console.WriteLine("error kind = " & failure.Kind.ToString() & ", field = " & failure.Field)
            End Try
        End Sub
    End Module
End Namespace
