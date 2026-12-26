#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Helmholtz;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is outside its allowed range or has a wrong shape.</summary>
    InvalidInput = 1,

    /// <summary>The model has no value for these inputs.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library stopped a failure inside the calculation.</summary>
    Panic = 5,

    /// <summary>An error of unknown kind.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 7,

    /// <summary>A correlation matrix is not symmetric, has no unit diagonal, or is not positive semi-definite.</summary>
    BadCorrelation = 8,

    /// <summary>The output is unavailable: the step across a formula change is larger than the deviation.</summary>
    Unavailable = 9,
}

/// <summary>The error of a call of the library, with the fields of the C error detail.</summary>
public sealed class HelmholtzException : Exception
{
    internal HelmholtzException(ErrorKind kind, int? inputPosition, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue, string field, string reason)
        : base(BuildMessage(kind, inputPosition, field, reason))
    {
        Kind = kind;
        InputPosition = inputPosition;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the input that caused the error, if the library names one.</summary>
    public int? InputPosition { get; }

    /// <summary>Gets the expected count or size, if the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count or size that was found, if the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the term or element at fault, if the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, if the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value that was found, if the library gives one.</summary>
    public double? FoundValue { get; }

    /// <summary>Gets the name of the field at fault, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the library, or an empty string.</summary>
    public string Reason { get; }

    internal static HelmholtzException Create(ErrorKind kind, int? inputPosition, string field, string reason) =>
        new(kind, inputPosition, null, null, null, null, null, field, reason);

    internal static unsafe HelmholtzException FromRaw(int code, in RawErrorDetail detail)
    {
        var kindNumber = code & 255;
        var kind = kindNumber is >= 1 and <= 9 ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        var position = (code >> 8) - 1;
        fixed (RawErrorDetail* d = &detail)
        {
            var set = d->set;
            var field = detail.code == code ? Marshal.PtrToStringUTF8((nint)d->field) ?? string.Empty : string.Empty;
            var reason = detail.code == code ? Marshal.PtrToStringUTF8((nint)d->reason) ?? string.Empty : string.Empty;
            return new HelmholtzException(
                kind,
                position >= 0 ? position : null,
                (set & 1) != 0 ? d->expected : null,
                (set & 2) != 0 ? d->found : null,
                (set & 4) != 0 ? d->index : null,
                (set & 8) != 0 ? d->expected_value : null,
                (set & 16) != 0 ? d->found_value : null,
                field,
                reason);
        }
    }

    private static string BuildMessage(ErrorKind kind, int? position, string field, string reason)
    {
        var text = kind.ToString();
        if (field.Length > 0)
        {
            text += ": " + field;
        }

        if (position is not null)
        {
            text += " (input " + position + ")";
        }

        return reason.Length > 0 ? text + ": " + reason : text;
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RawErrorDetail
{
    public int code;
    public uint set;
    public ulong expected;
    public ulong found;
    public ulong index;
    public double expected_value;
    public double found_value;
    public fixed byte field[32];
    public fixed byte reason[128];
}

/// <summary>Holds the memory that a call pins while the C library reads it.</summary>
internal sealed class Pins : IDisposable
{
    private readonly List<GCHandle> handles = [];

    internal static unsafe T* Copy<T>(ReadOnlySpan<T> items, Pins pins)
        where T : unmanaged => pins.Pin(items.ToArray());

    internal static unsafe T* CopyOrNull<T>(T[]? items, Pins pins)
        where T : unmanaged => items is { Length: > 0 } ? pins.Pin(items) : null;

    internal unsafe T* Pin<T>(T[] items)
        where T : unmanaged
    {
        var handle = GCHandle.Alloc(items, GCHandleType.Pinned);
        handles.Add(handle);
        return (T*)handle.AddrOfPinnedObject();
    }

    public void Dispose()
    {
        foreach (var handle in handles)
        {
            handle.Free();
        }

        handles.Clear();
    }
}
