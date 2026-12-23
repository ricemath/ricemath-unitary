using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Unitary;

/// <summary>The kind of an error of the C library.</summary>
public enum UnitaryErrorKind
{
    /// <summary>An argument is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value for this input.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library stopped a failure inside itself.</summary>
    Panic = 4,

    /// <summary>An error of a kind this version does not know.</summary>
    UnknownError = 5,
}

/// <summary>The error of a call to the library, with the error kind and the fields of the error detail.</summary>
public sealed class UnitaryException : Exception
{
    internal UnitaryException(UnitaryErrorKind kind, int? position, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base($"{kind}: {reason}" + (field.Length > 0 ? $" (argument {field})" : string.Empty))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public UnitaryErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the argument, or null when the library gives none.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the field or argument, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, when set.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count or size found, when set.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the entry, when set.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected number, when set.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the number found, when set.</summary>
    public double? FoundValue { get; }

    internal static void ThrowIfFailed(int status, Span<ulong> detail)
    {
        if (status == 0)
        {
            return;
        }

        ReadOnlySpan<byte> b = MemoryMarshal.AsBytes(detail);
        uint set = BinaryPrimitives.ReadUInt32LittleEndian(b[4..]);
        int rawKind = status & 0xff;
        var kind = rawKind is >= 1 and <= 5 ? (UnitaryErrorKind)rawKind : UnitaryErrorKind.UnknownError;
        int pos = (status >> 8) - 1;
        throw new UnitaryException(
            kind,
            pos >= 0 ? pos : null,
            Text(b.Slice(48, 32)),
            Text(b.Slice(80, 128)),
            (set & 1) != 0 ? BinaryPrimitives.ReadUInt64LittleEndian(b[8..]) : null,
            (set & 2) != 0 ? BinaryPrimitives.ReadUInt64LittleEndian(b[16..]) : null,
            (set & 4) != 0 ? BinaryPrimitives.ReadUInt64LittleEndian(b[24..]) : null,
            (set & 8) != 0 ? BinaryPrimitives.ReadDoubleLittleEndian(b[32..]) : null,
            (set & 16) != 0 ? BinaryPrimitives.ReadDoubleLittleEndian(b[40..]) : null);
    }

    private static string Text(ReadOnlySpan<byte> field)
    {
        int end = field.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? field : field[..end]);
    }
}
