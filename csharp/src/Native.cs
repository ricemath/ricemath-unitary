// Generated from capi/include/ricemath_unitary.h. Regenerate with the same layout when the header changes.
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Unitary;

internal static partial class Native
{
    internal const string Lib = "ricemath_unitary_capi";

    internal const string EnvVariable = "RICEMATH_UNITARY_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Lib + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib" : "lib" + Lib + ".so";
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return 0;
        }

        string file = FileName();
        string? fromEnv = Environment.GetEnvironmentVariable(EnvVariable);
        if (!string.IsNullOrEmpty(fromEnv) && NativeLibrary.TryLoad(fromEnv, out nint h1))
        {
            return h1;
        }

        string baseDir = AppContext.BaseDirectory;
        string[] candidates =
        [
            Path.Combine(baseDir, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", file),
            Path.Combine(baseDir, file),
        ];
        foreach (string candidate in candidates)
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint h2))
            {
                return h2;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out nint h3))
        {
            return h3;
        }

        throw new DllNotFoundException(
            $"The native library {file} was not found. Set the environment variable {EnvVariable} to the full path of {file}, or put {file} in a folder of the system library search path.");
    }

    [LibraryImport(Lib)]
    internal static partial nint rm_unitary_version();

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rx(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rx_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_ry(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_ry_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rz(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rz_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_u3(double theta, double phi, double lambda, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_u3_f32(float theta, float phi, float lambda, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_gate(double a, double b, double c, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_gate_f32(float a, float b, float c, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kron(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kron_f32(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zyz_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zyz_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_u3_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_u3_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zxz_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zxz_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_magic_basis(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_magic_basis_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_from_magic_basis(ReadOnlySpan<double> y, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_from_magic_basis_f32(ReadOnlySpan<float> y, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_symmetric_unitary_eigen(ReadOnlySpan<double> m, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_symmetric_unitary_eigen_f32(ReadOnlySpan<float> m, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_weyl_chamber(ReadOnlySpan<double> phases, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_weyl_chamber_f32(ReadOnlySpan<float> phases, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_weyl_coordinates(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_weyl_coordinates_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_makhlin_invariants(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_makhlin_invariants_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_makhlin_from_weyl(ReadOnlySpan<double> c, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_makhlin_from_weyl_f32(ReadOnlySpan<float> c, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kak_decompose(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kak_decompose_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kron_factor(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_kron_factor_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_unitarity_defect(nuint d, ReadOnlySpan<double> u, nuint u_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_unitarity_defect_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_trace_overlap(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_trace_overlap_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_process_fidelity(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_process_fidelity_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_average_gate_fidelity(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_average_gate_fidelity_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_average_gate_infidelity(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_average_gate_infidelity_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_frobenius_distance(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_frobenius_distance_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_phase_invariant_distance(nuint d, ReadOnlySpan<double> u, nuint u_len, ReadOnlySpan<double> v, nuint v_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_phase_invariant_distance_f32(nuint d, ReadOnlySpan<float> u, nuint u_len, ReadOnlySpan<float> v, nuint v_len, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_special_unitary(ReadOnlySpan<double> u, Span<double> ox, out double og, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_special_unitary_f32(ReadOnlySpan<float> u, Span<float> ox, out float og, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_xyx_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_xyx_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_xzx_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_xzx_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_yzy_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_yzy_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zsx_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_zsx_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_psx_angles(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_psx_angles_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rxx(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rxx_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_ryy(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_ryy_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rzz(double theta, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_rzz_f32(float theta, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cphase(double phi, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cphase_f32(float phi, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_fsim(double theta, double phi, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_fsim_f32(float theta, float phi, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_controlled(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_controlled_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_entangling_power_from_weyl(ReadOnlySpan<double> c, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_entangling_power_from_weyl_f32(ReadOnlySpan<float> c, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_entangling_power(ReadOnlySpan<double> u, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_entangling_power_f32(ReadOnlySpan<float> u, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_locally_equivalent(ReadOnlySpan<double> u, ReadOnlySpan<double> v, double tol, out int o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_locally_equivalent_f32(ReadOnlySpan<float> u, ReadOnlySpan<float> v, float tol, out int o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_schmidt_from_weyl(ReadOnlySpan<double> c, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_schmidt_from_weyl_f32(ReadOnlySpan<float> c, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_entanglement_from_weyl(ReadOnlySpan<double> c, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_entanglement_from_weyl_f32(ReadOnlySpan<float> c, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_entanglement(ReadOnlySpan<double> u, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_operator_entanglement_f32(ReadOnlySpan<float> u, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_diamond_distance_one_qubit(ReadOnlySpan<double> u, ReadOnlySpan<double> v, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_diamond_distance_one_qubit_f32(ReadOnlySpan<float> u, ReadOnlySpan<float> v, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_overlap(ReadOnlySpan<double> c, ReadOnlySpan<double> e, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_overlap_f32(ReadOnlySpan<float> c, ReadOnlySpan<float> e, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_process_fidelity(ReadOnlySpan<double> c, ReadOnlySpan<double> e, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_process_fidelity_f32(ReadOnlySpan<float> c, ReadOnlySpan<float> e, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_average_gate_infidelity(ReadOnlySpan<double> c, ReadOnlySpan<double> e, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_canonical_average_gate_infidelity_f32(ReadOnlySpan<float> c, ReadOnlySpan<float> e, out float o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_three_cnot_angles(ReadOnlySpan<double> c, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_three_cnot_angles_f32(ReadOnlySpan<float> c, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_three_cnot_circuit(ReadOnlySpan<double> angles, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_three_cnot_circuit_f32(ReadOnlySpan<float> angles, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_synthesize(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_synthesize_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_mirror_weyl_coordinates(ReadOnlySpan<double> u, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_mirror_weyl_coordinates_f32(ReadOnlySpan<float> u, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_mirror_from_weyl(ReadOnlySpan<double> c, Span<double> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_mirror_from_weyl_f32(ReadOnlySpan<float> c, Span<float> o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cnot_count_from_weyl(ReadOnlySpan<double> c, double tol, out uint o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cnot_count_from_weyl_f32(ReadOnlySpan<float> c, float tol, out uint o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cnot_count(ReadOnlySpan<double> u, double tol, out uint o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_cnot_count_f32(ReadOnlySpan<float> u, float tol, out uint o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_is_perfect_entangler(ReadOnlySpan<double> c, out int o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_is_perfect_entangler_f32(ReadOnlySpan<float> c, out int o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_diamond_distance_from_phases(ReadOnlySpan<double> phases, nuint phases_len, out double o, Span<ulong> detail);

    [LibraryImport(Lib)]
    internal static partial int rm_unitary_diamond_distance_from_phases_f32(ReadOnlySpan<float> phases, nuint phases_len, out float o, Span<ulong> detail);
}
