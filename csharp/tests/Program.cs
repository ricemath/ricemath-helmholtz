using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Helmholtz;

namespace Tests;

/// <summary>Console test program. It returns a non-zero exit code when a check fails.</summary>
public static class Program
{
    private const string Names = "alpha0 alphar power_terms gauss_terms nonanalytic_terms ancillary_pressure ancillary_liquid_density ancillary_vapor_density state density_pt flash_pt saturation_t saturation_p virial_b virial_c boyle_temperature surface_tension surface_tension_dt ancillary_pressure_dt ancillary_liquid_density_dt ancillary_vapor_density_dt sinh_cosh_terms double_exp_terms spinodal_densities ancillary_temperature saturation_p_from_ancillary state_derived vaporization saturation_slopes flash_ph flash_ps flash_tq flash_pq flash_trho virial_b_dt joule_thomson_zero_density joule_thomson_inversion_zero_density";

    private static readonly string[] CodeOnly = ["rm_helmholtz_error_kind", "rm_helmholtz_error_kind_name"];

    public static int Main(string[] args)
    {
        try
        {
            if (args.Length > 0 && args[0] == "--loader-fail")
            {
                Helmholtz.Version();
                return 1;
            }

            if (args.Length > 1)
            {
                Environment.SetEnvironmentVariable("RICEMATH_HELMHOLTZ_LIB", args[1]);
            }

            var tsv = args.Length > 0 ? args[0] : throw new InvalidOperationException("usage: Tests <fixture_results.tsv>");
            Coverage();
            Console.WriteLine("coverage: ok");
            var rows = Replay(tsv);
            Console.WriteLine("replay: " + rows + " fixture rows agree, four threads agree");
            Errors();
            Console.WriteLine("errors: ok");
            UncertainTests.Run();
            Console.WriteLine("uncertain: ok");
            Loader();
            Console.WriteLine("loader: ok");
            ReadmeExample();
            Console.WriteLine("readme example: ok");
            Console.WriteLine("C# tests passed");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("FAILED: " + error);
            return 1;
        }
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string text) => string.Concat(text.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool IsSingle(MethodInfo m)
    {
        static bool Single(Type t) => (t.IsArray ? t.GetElementType()! : t) is { } e && (e == typeof(float) || e.Name.EndsWith("F32", StringComparison.Ordinal));
        return m.Name.EndsWith("F32", StringComparison.Ordinal) || m.GetParameters().Any(p => Single(p.ParameterType)) || Single(m.ReturnType);
    }

    private static MethodInfo? Find(string pascalName, bool single) => typeof(Helmholtz).GetMethods(BindingFlags.Public | BindingFlags.Static)
        .Where(m => (m.Name == pascalName || m.Name == pascalName + "F32") && m.ReturnType != typeof(MeasuredResult) && m.GetParameters().All(p => !p.ParameterType.IsByRefLike))
        .FirstOrDefault(m => IsSingle(m) == single);

    private static void Coverage()
    {
        var header = File.ReadAllText("capi/include/ricemath_helmholtz.h");
        var readme = File.ReadAllText("csharp/README.md");
        var count = 0;
        foreach (var name in Regex.Matches(header, @"\b(rm_helmholtz_\w+)\(").Select(m => m.Groups[1].Value).Distinct())
        {
            // The forms of this language come with its own task.
            if (Regex.IsMatch(name, @"_(ratio|i64)$")
                && header.Contains(Regex.Replace(name, @"_(ratio|i64)$", string.Empty) + "(", StringComparison.Ordinal)) continue;
            count++;
            if (CodeOnly.Contains(name))
            {
                Check(readme.Contains(name, StringComparison.Ordinal), "README names no reason for " + name);
                continue;
            }

            var single = name.EndsWith("_f32", StringComparison.Ordinal);
            var method = Pascal(name["rm_helmholtz_".Length..].Replace("_f32", string.Empty, StringComparison.Ordinal));
            Check(Find(method, single) is not null, "missing method for " + name);
        }

        Check(count >= 80, "incomplete header coverage");
        Check(Helmholtz.Version().Length > 0, "version");
    }

    private sealed class Cursor(string text)
    {
        private readonly double[] values = text == "-" ? [] : text.Split(',').Select(s => BitConverter.UInt64BitsToDouble(ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();

        private int index;

        public int Remaining => values.Length - index;

        public double Next() => values[index++];

        public object Scalar(Type type)
        {
            var v = Next();
            return type == typeof(int) ? (object)(int)v : type == typeof(uint) ? (object)(uint)v : type == typeof(float) ? (object)(float)v : (object)v;
        }

        public Array Terms(Type array, int count)
        {
            var element = array.GetElementType()!;
            var result = Array.CreateInstance(element, count);
            for (var i = 0; i < count; i++)
            {
                result.SetValue(Model(element), i);
            }

            return result;
        }

        public object Model(Type type)
        {
            var ctor = type.GetConstructors().OrderByDescending(c => c.GetParameters().Length).First();
            var types = ctor.GetParameters().Select(p => p.ParameterType).ToArray();
            var first = Array.FindIndex(types, t => t.IsArray);
            var counts = new int[types.Length];
            var args = new object[types.Length];
            for (var i = 0; i < types.Length; i++)
            {
                if (i == first)
                {
                    for (var k = i; k < types.Length; k++)
                    {
                        counts[k] = (int)Next();
                    }
                }

                args[i] = types[i].IsArray ? Terms(types[i], counts[i]) : types[i].IsPrimitive ? Scalar(types[i]) : Model(types[i]);
            }

            return ctor.Invoke(args);
        }

        public void Finish() => Check(index == values.Length, "unconsumed fixture input");
    }

    private static object?[] Inputs(int k, MethodInfo method, Cursor c)
    {
        var types = method.GetParameters().Select(p => p.ParameterType).ToArray();
        var args = new object?[types.Length];
        if (k == 21)
        {
            var tau = c.Scalar(types[2]);
            args[0] = c.Terms(types[0], (int)c.Next());
            args[1] = c.Terms(types[1], c.Remaining / 2);
            args[2] = tau;
        }
        else if (types[0].IsArray)
        {
            for (var i = 1; i < types.Length; i++)
            {
                args[i] = c.Scalar(types[i]);
            }

            var width = types[0].GetElementType()!.GetConstructors().Max(x => x.GetParameters().Length);
            args[0] = c.Terms(types[0], c.Remaining / width);
        }
        else
        {
            args[0] = c.Model(types[0]);
            if (k == 25)
            {
                var min = c.Scalar(types[4]);
                var pressure = c.Scalar(types[5]);
                args[1] = c.Terms(types[1], (int)c.Next());
                args[2] = c.Terms(types[2], (int)c.Next());
                args[3] = c.Terms(types[3], c.Remaining / 2);
                args[4] = min;
                args[5] = pressure;
            }
            else
            {
                for (var i = 1; i < args.Length; i++)
                {
                    args[i] = c.Scalar(types[i]);
                }
            }
        }

        c.Finish();
        return args;
    }

    private static void Flatten(object value, List<double> output)
    {
        if (value.GetType().IsPrimitive)
        {
            output.Add(Convert.ToDouble(value, CultureInfo.InvariantCulture));
            return;
        }

        foreach (var p in value.GetType().GetConstructors().OrderByDescending(c => c.GetParameters().Length).First().GetParameters())
        {
            Flatten(value.GetType().GetProperty(p.Name!)!.GetValue(value)!, output);
        }
    }

    private static object Property(object value, string name) => value.GetType().GetProperty(name)!.GetValue(value)!;

    private static void ReplayRow(string line)
    {
        var row = line.Split('\t');
        var k = int.Parse(row[2], CultureInfo.InvariantCulture);
        var single = row[1] == "24";
        var name = Pascal(Names.Split(' ')[k]);
        var method = Find(name, single) ?? throw new InvalidOperationException("no method " + name);
        var args = Inputs(k, method, new Cursor(row[4]));
        var code = int.Parse(row[6], CultureInfo.InvariantCulture);
        try
        {
            var result = method.Invoke(null, args)!;
            Check(code == 0, "expected native rejection: " + line);
            var actual = new List<double>();
            if (k == 33)
            {
                var phase = (int)Property(result, "Phase");
                actual.Add(phase);
                if (phase != 0)
                {
                    Flatten(Property(result, "Quality"), actual);
                }

                Flatten(Property(result, phase == 0 ? "State" : "Flash"), actual);
            }
            else
            {
                Flatten(result, actual);
            }

            var expected = new Cursor(row[5]);
            Check(actual.Count == expected.Remaining, "result shape: " + line);
            foreach (var value in actual)
            {
                var want = expected.Next();
                Check(BitConverter.DoubleToInt64Bits(value) == BitConverter.DoubleToInt64Bits(want), name + " got " + value + " expected " + want + ": " + row[3]);
            }
        }
        catch (TargetInvocationException e) when (e.InnerException is HelmholtzException fault)
        {
            var field = fault.Field.Length == 0 ? "-" : fault.Field;
            Check(code != 0 && (int)fault.Kind == (code & 255) && field == row[7], "wrong native error: " + line + " got " + fault);
            Check(fault.Message.Contains(fault.Kind.ToString(), StringComparison.Ordinal), "message lacks the kind");
        }
    }

    private static int Replay(string path)
    {
        var lines = File.ReadAllLines(path);
        var count = 0;
        var seen = new bool[2, Names.Split(' ').Length];
        foreach (var line in lines.Where(l => !l.StartsWith("END ", StringComparison.Ordinal)))
        {
            ReplayRow(line);
            var r = line.Split('\t');
            seen[r[1] == "24" ? 1 : 0, int.Parse(r[2], CultureInfo.InvariantCulture)] = true;
            count++;
        }

        Check(lines.Length > 0 && lines[^1] == "END " + count, "missing END");
        Check(seen.Cast<bool>().All(x => x), "missing function or precision");
        var samples = lines.Where(s => s.StartsWith("R\t", StringComparison.Ordinal) && s.Split('\t')[6] == "0").Take(16).ToArray();
        var jobs = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            foreach (var s in samples)
            {
                ReplayRow(s);
            }
        })).ToArray();
        Task.WaitAll(jobs);
        return count;
    }

    private static void Errors()
    {
        var bad = new Ideal(0, 0, 1, [], []);
        var fault = Assert.Throws(() => Helmholtz.Alpha0(bad, 0.0, 1.0));
        Check(fault.Kind == ErrorKind.InvalidInput, "kind " + fault.Kind);
        Check(fault.Message.Contains("InvalidInput", StringComparison.Ordinal), "message");
        var other = Assert.Throws(() => Helmholtz.WaterViscosity(-1.0, 998.0));
        Check(other.Kind != 0, "kind");
        Check(Helmholtz.WaterViscosity(298.15, 998.0) > 0, "process continues");
    }

    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardError = true,
            RedirectStandardOutput = true,
        };
        info.ArgumentList.Add(typeof(Program).Assembly.Location);
        info.ArgumentList.Add("--loader-fail");
        info.Environment["RICEMATH_HELMHOLTZ_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-dir", "missing.so");
        using var process = Process.Start(info)!;
        var text = process.StandardError.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode != 0, "loader should fail");
        if (Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes")))
        {
            // The package brings its own library: a bad variable falls back to it and the call succeeds (exit code 1 comes from the test program itself).
            Check(process.ExitCode == 1 && text.Length == 0, "bundled library not used: " + text);
            return;
        }

        Check(text.Contains("RICEMATH_HELMHOLTZ_LIB", StringComparison.Ordinal) && text.Contains(Helmholtz.ExpectedLibraryName(), StringComparison.Ordinal), "loader message: " + text);
    }

    private static void ReadmeExample()
    {
        var readme = File.ReadAllText("csharp/README.md");
        CheckExample(readme, "csharp/tests/Example.cs", Example.Main);
        CheckExample(readme, "csharp/tests/ExampleUncertain.cs", ExampleUncertain.Main);
    }

    private static void CheckExample(string readme, string file, Action main)
    {
        var code = File.ReadAllText(file);
        Check(readme.Contains("```csharp\n" + code + "```", StringComparison.Ordinal), "README lacks the text of " + file);
        var saved = Console.Out;
        using var writer = new StringWriter { NewLine = "\n" };
        Console.SetOut(writer);
        try
        {
            main();
        }
        finally
        {
            Console.SetOut(saved);
        }

        Check(readme.Contains("```text\n" + writer + "```", StringComparison.Ordinal), "README output differs from the output of " + file + ":\n" + writer);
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

            throw new InvalidOperationException("expected a HelmholtzException");
        }
    }
}
