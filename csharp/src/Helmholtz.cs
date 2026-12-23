#nullable enable
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

/// <summary>Static methods for the calculations of the Helmholtz library.</summary>
public static partial class Helmholtz
{
    /// <summary>The name of the environment variable that names the C library file.</summary>
    public const string LibraryVariable = "RICEMATH_HELMHOLTZ_LIB";

    private static readonly object Gate = new();
    private static bool installed;

    static Helmholtz()
    {
        InstallResolver();
    }

    /// <summary>Gets the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_helmholtz_version()) ?? string.Empty;

    /// <summary>Gets the file name that the loader expects for this system.</summary>
    /// <returns>The file name.</returns>
    public static string ExpectedLibraryName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_helmholtz_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_helmholtz_capi.dylib" : "libricemath_helmholtz_capi.so";
    }

    private static string PortableRuntimeIdentifier()
    {
        var system = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        var architecture = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return system + "-" + architecture;
    }

    private static void CheckLength(int found, int expected, string name)
    {
        if (found != expected)
        {
            throw new ArgumentException(name + " must have the same length as x.", name);
        }
    }

    private static void InstallResolver()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            installed = true;
            NativeLibrary.SetDllImportResolver(typeof(Helmholtz).Assembly, Resolve);
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return 0;
        }

        var file = ExpectedLibraryName();
        var named = Environment.GetEnvironmentVariable(LibraryVariable);
        if (!string.IsNullOrEmpty(named) && NativeLibrary.TryLoad(named, out var handle))
        {
            return handle;
        }

        foreach (var candidate in new[]
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", PortableRuntimeIdentifier(), "native", file),
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", file),
            Path.Combine(AppContext.BaseDirectory, file),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            "Cannot load the C library. Set the environment variable " + LibraryVariable
            + " to the full path of the file " + file + ", or put " + file + " next to the program.");
    }
}
