Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Helmholtz

''' <summary>Test program for the Visual Basic page. It returns a non-zero exit code when a check fails.</summary>
Public Module Program
    ' Order of the functions in the replay data of the C# tests.
    Private Const Names As String = "alpha0 alphar power_terms gauss_terms nonanalytic_terms ancillary_pressure ancillary_liquid_density ancillary_vapor_density state density_pt flash_pt saturation_t saturation_p virial_b virial_c boyle_temperature surface_tension surface_tension_dt ancillary_pressure_dt ancillary_liquid_density_dt ancillary_vapor_density_dt sinh_cosh_terms double_exp_terms spinodal_densities ancillary_temperature saturation_p_from_ancillary state_derived vaporization saturation_slopes flash_ph flash_ps flash_tq flash_pq flash_trho virial_b_dt joule_thomson_zero_density joule_thomson_inversion_zero_density"

    Public Function Main(args As String()) As Integer
        Try
            If args.Length < 1 Then
                Throw New InvalidOperationException("usage: tests <fixture_results.tsv>")
            End If
            Dim rows = File.ReadAllLines(args(0))
            ReplayArray(rows)
            Console.WriteLine("array form: ok")
            ReplayStructure(rows)
            Console.WriteLine("structure form: ok")
            ReplaySingle(rows)
            Console.WriteLine("single form: ok")
            NumbersOnly()
            Console.WriteLine("numbers-only form: ok")
            MeasuredForm()
            Console.WriteLine("measured form: ok")
            Rejected()
            Console.WriteLine("rejected input: ok")
            PageNames()
            Console.WriteLine("page names: ok")
            Console.WriteLine("Visual Basic tests passed")
            Return 0
        Catch problem As Exception
            Console.Error.WriteLine("FAILED: " & problem.ToString())
            Return 1
        End Try
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Pascal(text As String) As String
        Return String.Concat(text.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
    End Function

    Private Function IsSingleType(t As Type) As Boolean
        Dim e = If(t.IsArray, t.GetElementType(), t)
        Return e Is GetType(Single) OrElse e.Name.EndsWith("F32", StringComparison.Ordinal)
    End Function

    Private Function IsSingle(m As MethodInfo) As Boolean
        Return m.Name.EndsWith("F32", StringComparison.Ordinal) OrElse
            m.GetParameters().Any(Function(p) IsSingleType(p.ParameterType)) OrElse IsSingleType(m.ReturnType)
    End Function

    Private Function Find(name As String, wantSingle As Boolean) As MethodInfo
        Return GetType(Helmholtz).GetMethods(BindingFlags.Public Or BindingFlags.Static).
            Where(Function(m) (m.Name = name OrElse m.Name = name & "F32") AndAlso m.ReturnType IsNot GetType(MeasuredResult) AndAlso m.GetParameters().All(Function(p) Not p.ParameterType.IsByRefLike)).
            FirstOrDefault(Function(m) IsSingle(m) = wantSingle)
    End Function

    ' Reads the hexadecimal doubles of one data row.
    Private NotInheritable Class Cursor
        Private ReadOnly values As Double()
        Private index As Integer

        Public Sub New(text As String)
            If text = "-" Then
                values = New Double() {}
            Else
                values = text.Split(","c).Select(Function(s) BitConverter.UInt64BitsToDouble(ULong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray()
            End If
        End Sub

        Public ReadOnly Property Remaining As Integer
            Get
                Return values.Length - index
            End Get
        End Property

        Public Function [Next]() As Double
            index += 1
            Return values(index - 1)
        End Function

        Public Function Scalar(type As Type) As Object
            Dim v = [Next]()
            If type Is GetType(Integer) Then Return CInt(v)
            If type Is GetType(UInteger) Then Return CUInt(v)
            If type Is GetType(Single) Then Return CSng(v)
            Return v
        End Function

        Public Function Terms(arrayType As Type, count As Integer) As Array
            Dim element = arrayType.GetElementType()
            Dim result = Array.CreateInstance(element, count)
            For i = 0 To count - 1
                result.SetValue(Model(element), i)
            Next
            Return result
        End Function

        Public Function Model(type As Type) As Object
            Dim ctor = type.GetConstructors().OrderByDescending(Function(c) c.GetParameters().Length).First()
            Dim types = ctor.GetParameters().Select(Function(p) p.ParameterType).ToArray()
            Dim first = Array.FindIndex(types, Function(t) t.IsArray)
            Dim counts(types.Length - 1) As Integer
            Dim args(types.Length - 1) As Object
            For i = 0 To types.Length - 1
                If i = first Then
                    For k = i To types.Length - 1
                        counts(k) = CInt([Next]())
                    Next
                End If
                If types(i).IsArray Then
                    args(i) = Terms(types(i), counts(i))
                ElseIf types(i).IsPrimitive Then
                    args(i) = Scalar(types(i))
                Else
                    args(i) = Model(types(i))
                End If
            Next
            Return ctor.Invoke(args)
        End Function

        Public Sub Finish()
            Check(index = values.Length, "unconsumed replay input")
        End Sub
    End Class

    Private Function Inputs(method As MethodInfo, c As Cursor) As Object()
        Dim types = method.GetParameters().Select(Function(p) p.ParameterType).ToArray()
        Dim args(types.Length - 1) As Object
        If types(0).IsArray Then
            For i = 1 To types.Length - 1
                args(i) = c.Scalar(types(i))
            Next
            Dim width = types(0).GetElementType().GetConstructors().Max(Function(x) x.GetParameters().Length)
            args(0) = c.Terms(types(0), c.Remaining \ width)
        Else
            args(0) = c.Model(types(0))
            For i = 1 To args.Length - 1
                args(i) = c.Scalar(types(i))
            Next
        End If
        c.Finish()
        Return args
    End Function

    Private Sub Flatten(value As Object, output As List(Of Double))
        If value.GetType().IsPrimitive Then
            output.Add(Convert.ToDouble(value, CultureInfo.InvariantCulture))
            Return
        End If
        Dim ctor = value.GetType().GetConstructors().OrderByDescending(Function(c) c.GetParameters().Length).First()
        For Each p In ctor.GetParameters()
            Flatten(value.GetType().GetProperty(p.Name).GetValue(value), output)
        Next
    End Sub

    ' Calls one function with the inputs of a data row and compares each bit of the result.
    Private Sub ReplayRow(line As String)
        Dim row = line.Split(ControlChars.Tab)
        Dim k = Integer.Parse(row(2), CultureInfo.InvariantCulture)
        Dim name = Pascal(Names.Split(" "c)(k))
        Dim method = Find(name, row(1) = "24")
        Check(method IsNot Nothing, "no method " & name)
        Dim args = Inputs(method, New Cursor(row(4)))
        Dim result = method.Invoke(Nothing, args)
        Dim actual As New List(Of Double)
        Flatten(result, actual)
        Dim expected As New Cursor(row(5))
        Check(actual.Count = expected.Remaining, "result shape: " & line)
        For Each value In actual
            Dim want = expected.Next()
            Check(BitConverter.DoubleToInt64Bits(value) = BitConverter.DoubleToInt64Bits(want), name & " got " & value.ToString("R", CultureInfo.InvariantCulture) & " expected " & want.ToString("R", CultureInfo.InvariantCulture))
        Next
    End Sub

    Private Function FirstRow(rows As String(), k As Integer, precision As String) As String
        Dim found = rows.FirstOrDefault(Function(l) l.StartsWith("R" & ControlChars.Tab, StringComparison.Ordinal) AndAlso
            l.Split(ControlChars.Tab)(2) = k.ToString(CultureInfo.InvariantCulture) AndAlso
            l.Split(ControlChars.Tab)(1) = precision AndAlso l.Split(ControlChars.Tab)(6) = "0")
        Check(found IsNot Nothing, "no replay row for function " & k.ToString(CultureInfo.InvariantCulture))
        Return found
    End Function

    ' Array form: PowerTerms takes a list of terms.
    Private Sub ReplayArray(rows As String())
        ReplayRow(FirstRow(rows, Array.IndexOf(Names.Split(" "c), "power_terms"), "53"))
    End Sub

    ' Structure form: State returns a record with many fields.
    Private Sub ReplayStructure(rows As String())
        ReplayRow(FirstRow(rows, Array.IndexOf(Names.Split(" "c), "state"), "53"))
    End Sub

    ' Single form: the same function with the Single types.
    Private Sub ReplaySingle(rows As String())
        ReplayRow(FirstRow(rows, Array.IndexOf(Names.Split(" "c), "state"), "24"))
    End Sub

    ' Reads the number after a label in the example output of the C# page.
    Private Function PageNumber(label As String, stopAt As String) As String
        Dim page = File.ReadAllText("csharp/README.md")
        Dim m = Regex.Match(page, "^" & Regex.Escape(label) & "(\S+)" & stopAt, RegexOptions.Multiline)
        Check(m.Success, "C# page has no line " & label)
        Return m.Groups(1).Value
    End Function

    Private Sub NumbersOnly()
        Dim want = Double.Parse(PageNumber("viscosity = ", " Pa s"), CultureInfo.InvariantCulture)
        Dim got = Helmholtz.WaterViscosity(298.15, 998.0)
        Check(Math.Abs(got - want) <= 1.0E-12 * Math.Abs(want), "water viscosity " & got.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Sub MeasuredForm()
        Dim page = File.ReadAllText("csharp/README.md")
        Dim m = Regex.Match(page, "^uncertain viscosity = (\S+) \+/- (\S+) Pa s", RegexOptions.Multiline)
        Check(m.Success, "C# page has no uncertain line")
        Dim result = Helmholtz.WaterViscosity(New Measured(298.15, 0.1), New Measured(998.0, 0.5))
        Dim plain = Helmholtz.WaterViscosity(298.15, 998.0)
        Check(BitConverter.DoubleToInt64Bits(result.Value) = BitConverter.DoubleToInt64Bits(plain), "value differs from the plain call")
        Dim wantStd = Double.Parse(m.Groups(2).Value, CultureInfo.InvariantCulture)
        Check(Math.Abs(result.StdDev - wantStd) <= 1.0E-5 * wantStd, "standard deviation " & result.StdDev.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Sub Rejected()
        Dim caught As HelmholtzException = Nothing
        Try
            Helmholtz.WaterViscosity(-1.0, 998.0)
        Catch failure As HelmholtzException
            caught = failure
        End Try
        Check(caught IsNot Nothing, "expected a HelmholtzException")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "t", "field " & caught.Field)
        Check(Helmholtz.WaterViscosity(298.15, 998.0) > 0, "the process continues")
    End Sub

    ' Each function heading of the page must name a method of the assembly.
    Private Sub PageNames()
        Dim page = File.ReadAllLines("vb/README.md")
        Dim count = 0
        For Each line In page.Where(Function(l) l.StartsWith("### ", StringComparison.Ordinal))
            Dim name = line.Substring(4).Trim().Trim("`"c)
            count += 1
            Check(GetType(Helmholtz).GetMethods(BindingFlags.Public Or BindingFlags.Static).Any(Function(m) m.Name = name OrElse m.Name = name & "F32"), "page names a function that the assembly lacks: " & name)
        Next
        Check(count >= 40, "the page has too few function sections")
    End Sub
End Module
