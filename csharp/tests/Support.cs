using System.Globalization;
using System.Numerics;

namespace RiceMath.Unitary.Tests;

internal sealed class TestFailure(string message) : Exception(message);

internal static partial class Dispatch
{
    internal static void Expect(bool ok, string message)
    {
        if (!ok)
        {
            throw new TestFailure(message);
        }
    }

    internal static double[] Take(double[] a, ref int k, int n)
    {
        Expect(k + n <= a.Length, "too few arguments in a row");
        double[] part = a[k..(k + n)];
        k += n;
        return part;
    }

    internal static double[] Slice(double[] a, ref int k, bool last, int d)
    {
        int n = last ? a.Length - k : (d >= 1 && d <= 16 && 2 * d * d <= a.Length ? 2 * d * d : (a.Length / 2) / 2 * 2);
        return Take(a, ref k, n);
    }

    internal static float[] ToF(double[] a) => Array.ConvertAll(a, x => (float)x);

    internal static void Done(int k, int n, string fn) => Expect(k == n, $"argument count of {fn}: {k} of {n}");

    private static double[] D(float[] a) => Array.ConvertAll(a, x => (double)x);

    private static double[] Cat(params double[][] parts) => parts.SelectMany(p => p).ToArray();

    private static double[] Mm(Mat2 m) => m.ReIm;

    private static double[] Mm(Mat2F m) => D(m.ReIm);

    internal static double[] Flat(Mat2 r) => r.ReIm;

    internal static double[] Flat(Mat2F r) => D(r.ReIm);

    internal static double[] Flat(Mat4 r) => r.ReIm;

    internal static double[] Flat(Mat4F r) => D(r.ReIm);

    internal static double[] Flat(EulerAngles r) => [r.Theta, r.Phi, r.Lambda, r.Phase];

    internal static double[] Flat(EulerAnglesF r) => [r.Theta, r.Phi, r.Lambda, r.Phase];

    internal static double[] Flat(SymmetricEigen r) => Cat(r.Phases, r.O);

    internal static double[] Flat(SymmetricEigenF r) => Cat(D(r.Phases), D(r.O));

    internal static double[] Flat(ChamberReduction r) => Cat(r.Theta, r.Raw, r.C);

    internal static double[] Flat(ChamberReductionF r) => Cat(D(r.Theta), D(r.Raw), D(r.C));

    internal static double[] Flat(LocalFactors r) => Cat([r.Phase], Mm(r.A), Mm(r.B));

    internal static double[] Flat(LocalFactorsF r) => Cat([r.Phase], Mm(r.A), Mm(r.B));

    internal static double[] Flat(KakDecomposition r) => Cat([r.Phase], Mm(r.A0), Mm(r.A1), r.C, Mm(r.B0), Mm(r.B1));

    internal static double[] Flat(KakDecompositionF r) => Cat([r.Phase], Mm(r.A0), Mm(r.A1), D(r.C), Mm(r.B0), Mm(r.B1));

    internal static double[] Flat(SpecialUnitaryResult r) => Cat(r.X.ReIm, [r.G]);

    internal static double[] Flat(SpecialUnitaryResultF r) => Cat(D(r.X.ReIm), [r.G]);

    internal static double[] Flat(double[] r) => r;

    internal static double[] Flat(float[] r) => D(r);

    internal static double[] Flat(double r) => [r];

    internal static double[] Flat(float r) => [r];

    internal static double[] Flat(Complex r) => [r.Real, r.Imaginary];

    internal static double[] Flat(ComplexF r) => [r.Re, r.Im];

    internal static double[] Flat(bool r) => [r ? 1 : 0];

    internal static double[] Flat(uint r) => [r];

    internal static double Num(string s) => s switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    internal static double[] Numbers(string s) => s == "-" ? [] : s.Split(';').Select(Num).ToArray();

    internal static string RepoFile(string relative)
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_unitary.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        if (dir is null)
        {
            dir = Directory.GetCurrentDirectory();
        }

        return Path.Combine(dir, relative);
    }
}
