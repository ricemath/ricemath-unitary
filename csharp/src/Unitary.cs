// Generated from capi/include/ricemath_unitary.h. Regenerate with the same layout when the header changes.
using System.Numerics;
using System.Runtime.InteropServices;

namespace RiceMath.Unitary;

/// <summary>Quantum gates, their comparison and their decomposition. Each method has a double form and a float form.</summary>
public static class UnitaryLibrary
{
    /// <summary>Returns the version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_unitary_version()) ?? string.Empty;

    /// <summary>Largest side d of a square matrix in the slice functions.</summary>
    public const int MaxDim = 16;

    public static Mat2 Rx(double theta)
    {
        Span<double> o = stackalloc double[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rx(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2(o.ToArray());
    }

    public static Mat2F Rx(float theta)
    {
        Span<float> o = stackalloc float[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rx_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2F(o.ToArray());
    }

    public static Mat2 Ry(double theta)
    {
        Span<double> o = stackalloc double[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_ry(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2(o.ToArray());
    }

    public static Mat2F Ry(float theta)
    {
        Span<float> o = stackalloc float[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_ry_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2F(o.ToArray());
    }

    public static Mat2 Rz(double theta)
    {
        Span<double> o = stackalloc double[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rz(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2(o.ToArray());
    }

    public static Mat2F Rz(float theta)
    {
        Span<float> o = stackalloc float[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rz_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2F(o.ToArray());
    }

    public static Mat2 U3(double theta, double phi, double lambda)
    {
        Span<double> o = stackalloc double[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_u3(theta, phi, lambda, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2(o.ToArray());
    }

    public static Mat2F U3(float theta, float phi, float lambda)
    {
        Span<float> o = stackalloc float[8];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_u3_f32(theta, phi, lambda, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat2F(o.ToArray());
    }

    public static Mat4 CanonicalGate(double a, double b, double c)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_gate(a, b, c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F CanonicalGate(float a, float b, float c)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_gate_f32(a, b, c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Kron(Mat2 a, Mat2 b)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kron(Check.Array(a.ReIm, 8, nameof(a)), Check.Array(b.ReIm, 8, nameof(b)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Kron(Mat2F a, Mat2F b)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kron_f32(Check.Array(a.ReIm, 8, nameof(a)), Check.Array(b.ReIm, 8, nameof(b)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static EulerAngles ZyzAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zyz_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF ZyzAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zyz_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static EulerAngles U3Angles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_u3_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF U3Angles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_u3_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static EulerAngles ZxzAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zxz_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF ZxzAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zxz_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static Mat4 MagicBasis(Mat4 u)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_magic_basis(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F MagicBasis(Mat4F u)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_magic_basis_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 FromMagicBasis(Mat4 y)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_from_magic_basis(Check.Array(y.ReIm, 32, nameof(y)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F FromMagicBasis(Mat4F y)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_from_magic_basis_f32(Check.Array(y.ReIm, 32, nameof(y)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static SymmetricEigen SymmetricUnitaryEigen(Mat4 m)
    {
        Span<double> o = stackalloc double[20];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_symmetric_unitary_eigen(Check.Array(m.ReIm, 32, nameof(m)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new SymmetricEigen(o[..4].ToArray(), o[4..20].ToArray());
    }

    public static SymmetricEigenF SymmetricUnitaryEigen(Mat4F m)
    {
        Span<float> o = stackalloc float[20];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_symmetric_unitary_eigen_f32(Check.Array(m.ReIm, 32, nameof(m)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new SymmetricEigenF(o[..4].ToArray(), o[4..20].ToArray());
    }

    public static ChamberReduction WeylChamber(ReadOnlySpan<double> phases)
    {
        Check.Fixed(phases.Length, 4, nameof(phases));
        Span<double> o = stackalloc double[64];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_weyl_chamber(phases, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return Build.Chamber(o);
    }

    public static ChamberReductionF WeylChamber(ReadOnlySpan<float> phases)
    {
        Check.Fixed(phases.Length, 4, nameof(phases));
        Span<float> o = stackalloc float[64];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_weyl_chamber_f32(phases, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return Build.Chamber(o);
    }

    public static double[] WeylCoordinates(Mat4 u)
    {
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_weyl_coordinates(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] WeylCoordinates(Mat4F u)
    {
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_weyl_coordinates_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static double[] MakhlinInvariants(Mat4 u)
    {
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_makhlin_invariants(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] MakhlinInvariants(Mat4F u)
    {
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_makhlin_invariants_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static double[] MakhlinFromWeyl(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_makhlin_from_weyl(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] MakhlinFromWeyl(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_makhlin_from_weyl_f32(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static KakDecomposition KakDecompose(Mat4 u)
    {
        Span<double> o = stackalloc double[36];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kak_decompose(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new KakDecomposition(o[0], new Mat2(o[1..9].ToArray()), new Mat2(o[9..17].ToArray()), o[17..20].ToArray(), new Mat2(o[20..28].ToArray()), new Mat2(o[28..36].ToArray()));
    }

    public static KakDecompositionF KakDecompose(Mat4F u)
    {
        Span<float> o = stackalloc float[36];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kak_decompose_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new KakDecompositionF(o[0], new Mat2F(o[1..9].ToArray()), new Mat2F(o[9..17].ToArray()), o[17..20].ToArray(), new Mat2F(o[20..28].ToArray()), new Mat2F(o[28..36].ToArray()));
    }

    public static LocalFactors KronFactor(Mat4 u)
    {
        Span<double> o = stackalloc double[17];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kron_factor(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new LocalFactors(o[0], new Mat2(o[1..9].ToArray()), new Mat2(o[9..17].ToArray()));
    }

    public static LocalFactorsF KronFactor(Mat4F u)
    {
        Span<float> o = stackalloc float[17];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_kron_factor_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new LocalFactorsF(o[0], new Mat2F(o[1..9].ToArray()), new Mat2F(o[9..17].ToArray()));
    }

    public static double UnitarityDefect(int d, ReadOnlySpan<double> u)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_unitarity_defect((nuint)d, u, (nuint)(u.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float UnitarityDefect(int d, ReadOnlySpan<float> u)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_unitarity_defect_f32((nuint)d, u, (nuint)(u.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static Complex TraceOverlap(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<double> o = stackalloc double[2];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_trace_overlap((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Complex(o[0], o[1]);
    }

    public static ComplexF TraceOverlap(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<float> o = stackalloc float[2];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_trace_overlap_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new ComplexF(o[0], o[1]);
    }

    public static double ProcessFidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_process_fidelity((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float ProcessFidelity(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_process_fidelity_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double AverageGateFidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_average_gate_fidelity((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float AverageGateFidelity(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_average_gate_fidelity_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double AverageGateInfidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_average_gate_infidelity((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float AverageGateInfidelity(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_average_gate_infidelity_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double FrobeniusDistance(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_frobenius_distance((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float FrobeniusDistance(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_frobenius_distance_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double PhaseInvariantDistance(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_phase_invariant_distance((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float PhaseInvariantDistance(int d, ReadOnlySpan<float> u, ReadOnlySpan<float> v)
    {
        Check.Dim(d);
        Check.Even(u.Length, nameof(u));
        Check.Even(v.Length, nameof(v));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_phase_invariant_distance_f32((nuint)d, u, (nuint)(u.Length / 2), v, (nuint)(v.Length / 2), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static SpecialUnitaryResult SpecialUnitary(Mat4 u)
    {
        Span<double> ox = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_special_unitary(Check.Array(u.ReIm, 32, nameof(u)), ox, out double og, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new SpecialUnitaryResult(new Mat4(ox.ToArray()), og);
    }

    public static SpecialUnitaryResultF SpecialUnitary(Mat4F u)
    {
        Span<float> ox = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_special_unitary_f32(Check.Array(u.ReIm, 32, nameof(u)), ox, out float og, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new SpecialUnitaryResultF(new Mat4F(ox.ToArray()), og);
    }

    public static EulerAngles XyxAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_xyx_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF XyxAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_xyx_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static EulerAngles XzxAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_xzx_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF XzxAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_xzx_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static EulerAngles YzyAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_yzy_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAngles(o[0], o[1], o[2], o[3]);
    }

    public static EulerAnglesF YzyAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_yzy_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new EulerAnglesF(o[0], o[1], o[2], o[3]);
    }

    public static double[] ZsxAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zsx_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] ZsxAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_zsx_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static double[] PsxAngles(Mat2 u)
    {
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_psx_angles(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] PsxAngles(Mat2F u)
    {
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_psx_angles_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static Mat4 Rxx(double theta)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rxx(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Rxx(float theta)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rxx_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Ryy(double theta)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_ryy(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Ryy(float theta)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_ryy_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Rzz(double theta)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rzz(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Rzz(float theta)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_rzz_f32(theta, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Cphase(double phi)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cphase(phi, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Cphase(float phi)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cphase_f32(phi, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Fsim(double theta, double phi)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_fsim(theta, phi, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Fsim(float theta, float phi)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_fsim_f32(theta, phi, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Controlled(Mat2 u)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_controlled(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Controlled(Mat2F u)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_controlled_f32(Check.Array(u.ReIm, 8, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static double EntanglingPowerFromWeyl(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_entangling_power_from_weyl(c, out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float EntanglingPowerFromWeyl(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_entangling_power_from_weyl_f32(c, out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double EntanglingPower(Mat4 u)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_entangling_power(Check.Array(u.ReIm, 32, nameof(u)), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float EntanglingPower(Mat4F u)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_entangling_power_f32(Check.Array(u.ReIm, 32, nameof(u)), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static bool LocallyEquivalent(Mat4 u, Mat4 v, double tol)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_locally_equivalent(Check.Array(u.ReIm, 32, nameof(u)), Check.Array(v.ReIm, 32, nameof(v)), tol, out int o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o != 0;
    }

    public static bool LocallyEquivalent(Mat4F u, Mat4F v, float tol)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_locally_equivalent_f32(Check.Array(u.ReIm, 32, nameof(u)), Check.Array(v.ReIm, 32, nameof(v)), tol, out int o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o != 0;
    }

    public static double[] OperatorSchmidtFromWeyl(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<double> o = stackalloc double[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_schmidt_from_weyl(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] OperatorSchmidtFromWeyl(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<float> o = stackalloc float[4];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_schmidt_from_weyl_f32(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static double OperatorEntanglementFromWeyl(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_entanglement_from_weyl(c, out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float OperatorEntanglementFromWeyl(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_entanglement_from_weyl_f32(c, out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double OperatorEntanglement(Mat4 u)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_entanglement(Check.Array(u.ReIm, 32, nameof(u)), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float OperatorEntanglement(Mat4F u)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_operator_entanglement_f32(Check.Array(u.ReIm, 32, nameof(u)), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double DiamondDistanceOneQubit(Mat2 u, Mat2 v)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_diamond_distance_one_qubit(Check.Array(u.ReIm, 8, nameof(u)), Check.Array(v.ReIm, 8, nameof(v)), out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float DiamondDistanceOneQubit(Mat2F u, Mat2F v)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_diamond_distance_one_qubit_f32(Check.Array(u.ReIm, 8, nameof(u)), Check.Array(v.ReIm, 8, nameof(v)), out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static Complex CanonicalOverlap(ReadOnlySpan<double> c, ReadOnlySpan<double> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<double> o = stackalloc double[2];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_overlap(c, e, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Complex(o[0], o[1]);
    }

    public static ComplexF CanonicalOverlap(ReadOnlySpan<float> c, ReadOnlySpan<float> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<float> o = stackalloc float[2];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_overlap_f32(c, e, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new ComplexF(o[0], o[1]);
    }

    public static double CanonicalProcessFidelity(ReadOnlySpan<double> c, ReadOnlySpan<double> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_process_fidelity(c, e, out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float CanonicalProcessFidelity(ReadOnlySpan<float> c, ReadOnlySpan<float> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_process_fidelity_f32(c, e, out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double CanonicalAverageGateInfidelity(ReadOnlySpan<double> c, ReadOnlySpan<double> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_average_gate_infidelity(c, e, out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float CanonicalAverageGateInfidelity(ReadOnlySpan<float> c, ReadOnlySpan<float> e)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Check.Fixed(e.Length, 3, nameof(e));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_canonical_average_gate_infidelity_f32(c, e, out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static double[] ThreeCnotAngles(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_three_cnot_angles(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] ThreeCnotAngles(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_three_cnot_angles_f32(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static Mat4 ThreeCnotCircuit(ReadOnlySpan<double> angles)
    {
        Check.Fixed(angles.Length, 3, nameof(angles));
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_three_cnot_circuit(angles, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F ThreeCnotCircuit(ReadOnlySpan<float> angles)
    {
        Check.Fixed(angles.Length, 3, nameof(angles));
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_three_cnot_circuit_f32(angles, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static Mat4 Synthesize(Mat4 u)
    {
        Span<double> o = stackalloc double[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_synthesize(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4(o.ToArray());
    }

    public static Mat4F Synthesize(Mat4F u)
    {
        Span<float> o = stackalloc float[32];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_synthesize_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return new Mat4F(o.ToArray());
    }

    public static double[] MirrorWeylCoordinates(Mat4 u)
    {
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_mirror_weyl_coordinates(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] MirrorWeylCoordinates(Mat4F u)
    {
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_mirror_weyl_coordinates_f32(Check.Array(u.ReIm, 32, nameof(u)), o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static double[] MirrorFromWeyl(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<double> o = stackalloc double[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_mirror_from_weyl(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static float[] MirrorFromWeyl(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<float> o = stackalloc float[3];
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_mirror_from_weyl_f32(c, o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o.ToArray();
    }

    public static uint CnotCountFromWeyl(ReadOnlySpan<double> c, double tol)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cnot_count_from_weyl(c, tol, out uint o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static uint CnotCountFromWeyl(ReadOnlySpan<float> c, float tol)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cnot_count_from_weyl_f32(c, tol, out uint o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static uint CnotCount(Mat4 u, double tol)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cnot_count(Check.Array(u.ReIm, 32, nameof(u)), tol, out uint o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static uint CnotCount(Mat4F u, float tol)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_cnot_count_f32(Check.Array(u.ReIm, 32, nameof(u)), tol, out uint o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static bool IsPerfectEntangler(ReadOnlySpan<double> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_is_perfect_entangler(c, out int o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o != 0;
    }

    public static bool IsPerfectEntangler(ReadOnlySpan<float> c)
    {
        Check.Fixed(c.Length, 3, nameof(c));
        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_is_perfect_entangler_f32(c, out int o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o != 0;
    }

    public static double DiamondDistanceFromPhases(ReadOnlySpan<double> phases)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_diamond_distance_from_phases(phases, (nuint)phases.Length, out double o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }

    public static float DiamondDistanceFromPhases(ReadOnlySpan<float> phases)
    {

        Span<ulong> detail = stackalloc ulong[26];
        int status = Native.rm_unitary_diamond_distance_from_phases_f32(phases, (nuint)phases.Length, out float o, detail);
        UnitaryException.ThrowIfFailed(status, detail);
        return o;
    }
}
