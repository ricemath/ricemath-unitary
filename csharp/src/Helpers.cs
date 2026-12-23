using System.Runtime.InteropServices;

namespace RiceMath.Unitary;

internal static class Check
{
    internal static void Dim(int d)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(d);
    }

    internal static void Even(int length, string name)
    {
        if (length % 2 != 0)
        {
            throw new ArgumentException("A complex slice holds real and imaginary parts in pairs, so its length is even.", name);
        }
    }

    internal static void Fixed(int length, int n, string name)
    {
        if (length != n)
        {
            throw new ArgumentException($"The slice must hold {n} numbers.", name);
        }
    }

    internal static T[] Array<T>(T[]? value, int n, string name)
    {
        if (value is null || value.Length != n)
        {
            throw new ArgumentException($"The matrix must hold {n} numbers.", name);
        }

        return value;
    }
}

internal static class Build
{
    private static ChamberMove[] Moves(ReadOnlySpan<byte> bytes, int at, int countAt)
    {
        uint count = MemoryMarshal.Read<uint>(bytes[countAt..]);
        int n = (int)Math.Min(count, 10u);
        var moves = new ChamberMove[n];
        for (int i = 0; i < n; i++)
        {
            ReadOnlySpan<int> m = MemoryMarshal.Cast<byte, int>(bytes.Slice(at + (12 * i), 12));
            moves[i] = new ChamberMove((ChamberMoveKind)m[0], m[1], m[2]);
        }

        return moves;
    }

    internal static ChamberReduction Chamber(Span<double> o)
    {
        return new ChamberReduction(o[..4].ToArray(), o[4..7].ToArray(), o[7..10].ToArray(), Moves(MemoryMarshal.AsBytes(o), 80, 200));
    }

    internal static ChamberReductionF Chamber(Span<float> o)
    {
        return new ChamberReductionF(o[..4].ToArray(), o[4..7].ToArray(), o[7..10].ToArray(), Moves(MemoryMarshal.AsBytes(o), 40, 160));
    }
}
