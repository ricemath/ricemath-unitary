// Generated from capi/include/ricemath_unitary.h. Regenerate with the same layout when the header changes.
using System.Numerics;
using RiceMath.Unitary;

namespace RiceMath.Unitary.Tests;

internal static partial class Dispatch
{
    internal static double[] Call64(string fn, double[] a, int d)
    {
        switch (fn)
        {
            case "rx":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rx(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "ry":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Ry(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rz":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rz(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "u3":
                {
                    int k = 0;
                    var r = UnitaryLibrary.U3(a[k++], a[k++], a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_gate":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalGate(a[k++], a[k++], a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kron":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Kron(new Mat2(Take(a, ref k, 8)), new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zyz_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZyzAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "u3_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.U3Angles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zxz_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZxzAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "magic_basis":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MagicBasis(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "from_magic_basis":
                {
                    int k = 0;
                    var r = UnitaryLibrary.FromMagicBasis(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "symmetric_unitary_eigen":
                {
                    int k = 0;
                    var r = UnitaryLibrary.SymmetricUnitaryEigen(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "weyl_chamber":
                {
                    int k = 0;
                    var r = UnitaryLibrary.WeylChamber(Take(a, ref k, 4));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "weyl_coordinates":
                {
                    int k = 0;
                    var r = UnitaryLibrary.WeylCoordinates(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "makhlin_invariants":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MakhlinInvariants(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "makhlin_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MakhlinFromWeyl(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kak_decompose":
                {
                    int k = 0;
                    var r = UnitaryLibrary.KakDecompose(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kron_factor":
                {
                    int k = 0;
                    var r = UnitaryLibrary.KronFactor(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "unitarity_defect":
                {
                    int k = 0;
                    var r = UnitaryLibrary.UnitarityDefect(d, Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "trace_overlap":
                {
                    int k = 0;
                    var r = UnitaryLibrary.TraceOverlap(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "process_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ProcessFidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "average_gate_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.AverageGateFidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "average_gate_infidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.AverageGateInfidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "frobenius_distance":
                {
                    int k = 0;
                    var r = UnitaryLibrary.FrobeniusDistance(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "phase_invariant_distance":
                {
                    int k = 0;
                    var r = UnitaryLibrary.PhaseInvariantDistance(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "special_unitary":
                {
                    int k = 0;
                    var r = UnitaryLibrary.SpecialUnitary(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "xyx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.XyxAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "xzx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.XzxAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "yzy_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.YzyAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zsx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZsxAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "psx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.PsxAngles(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rxx":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rxx(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "ryy":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Ryy(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rzz":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rzz(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cphase":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Cphase(a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "fsim":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Fsim(a[k++], a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "controlled":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Controlled(new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "entangling_power_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.EntanglingPowerFromWeyl(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "entangling_power":
                {
                    int k = 0;
                    var r = UnitaryLibrary.EntanglingPower(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "locally_equivalent":
                {
                    int k = 0;
                    var r = UnitaryLibrary.LocallyEquivalent(new Mat4(Take(a, ref k, 32)), new Mat4(Take(a, ref k, 32)), a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_schmidt_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorSchmidtFromWeyl(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_entanglement_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorEntanglementFromWeyl(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_entanglement":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorEntanglement(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "diamond_distance_one_qubit":
                {
                    int k = 0;
                    var r = UnitaryLibrary.DiamondDistanceOneQubit(new Mat2(Take(a, ref k, 8)), new Mat2(Take(a, ref k, 8)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_overlap":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalOverlap(Take(a, ref k, 3), Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_process_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalProcessFidelity(Take(a, ref k, 3), Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_average_gate_infidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalAverageGateInfidelity(Take(a, ref k, 3), Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "three_cnot_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ThreeCnotAngles(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "three_cnot_circuit":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ThreeCnotCircuit(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "synthesize":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Synthesize(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "mirror_weyl_coordinates":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MirrorWeylCoordinates(new Mat4(Take(a, ref k, 32)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "mirror_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MirrorFromWeyl(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cnot_count_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CnotCountFromWeyl(Take(a, ref k, 3), a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cnot_count":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CnotCount(new Mat4(Take(a, ref k, 32)), a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "is_perfect_entangler":
                {
                    int k = 0;
                    var r = UnitaryLibrary.IsPerfectEntangler(Take(a, ref k, 3));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "diamond_distance_from_phases":
                {
                    int k = 0;
                    var r = UnitaryLibrary.DiamondDistanceFromPhases(Slice(a, ref k, true, d));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            default:
                throw new InvalidOperationException("no C# method for " + fn);
        }
    }

    internal static double[] Call32(string fn, double[] a, int d)
    {
        switch (fn)
        {
            case "rx":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rx((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "ry":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Ry((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rz":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rz((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "u3":
                {
                    int k = 0;
                    var r = UnitaryLibrary.U3((float)a[k++], (float)a[k++], (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_gate":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalGate((float)a[k++], (float)a[k++], (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kron":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Kron(new Mat2F(ToF(Take(a, ref k, 8))), new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zyz_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZyzAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "u3_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.U3Angles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zxz_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZxzAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "magic_basis":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MagicBasis(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "from_magic_basis":
                {
                    int k = 0;
                    var r = UnitaryLibrary.FromMagicBasis(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "symmetric_unitary_eigen":
                {
                    int k = 0;
                    var r = UnitaryLibrary.SymmetricUnitaryEigen(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "weyl_chamber":
                {
                    int k = 0;
                    var r = UnitaryLibrary.WeylChamber(ToF(Take(a, ref k, 4)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "weyl_coordinates":
                {
                    int k = 0;
                    var r = UnitaryLibrary.WeylCoordinates(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "makhlin_invariants":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MakhlinInvariants(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "makhlin_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MakhlinFromWeyl(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kak_decompose":
                {
                    int k = 0;
                    var r = UnitaryLibrary.KakDecompose(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "kron_factor":
                {
                    int k = 0;
                    var r = UnitaryLibrary.KronFactor(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "unitarity_defect":
                {
                    int k = 0;
                    var r = UnitaryLibrary.UnitarityDefect(d, ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "trace_overlap":
                {
                    int k = 0;
                    var r = UnitaryLibrary.TraceOverlap(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "process_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ProcessFidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "average_gate_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.AverageGateFidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "average_gate_infidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.AverageGateInfidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "frobenius_distance":
                {
                    int k = 0;
                    var r = UnitaryLibrary.FrobeniusDistance(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "phase_invariant_distance":
                {
                    int k = 0;
                    var r = UnitaryLibrary.PhaseInvariantDistance(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "special_unitary":
                {
                    int k = 0;
                    var r = UnitaryLibrary.SpecialUnitary(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "xyx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.XyxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "xzx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.XzxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "yzy_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.YzyAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "zsx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ZsxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "psx_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.PsxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rxx":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rxx((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "ryy":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Ryy((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "rzz":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Rzz((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cphase":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Cphase((float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "fsim":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Fsim((float)a[k++], (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "controlled":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Controlled(new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "entangling_power_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.EntanglingPowerFromWeyl(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "entangling_power":
                {
                    int k = 0;
                    var r = UnitaryLibrary.EntanglingPower(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "locally_equivalent":
                {
                    int k = 0;
                    var r = UnitaryLibrary.LocallyEquivalent(new Mat4F(ToF(Take(a, ref k, 32))), new Mat4F(ToF(Take(a, ref k, 32))), (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_schmidt_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorSchmidtFromWeyl(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_entanglement_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorEntanglementFromWeyl(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "operator_entanglement":
                {
                    int k = 0;
                    var r = UnitaryLibrary.OperatorEntanglement(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "diamond_distance_one_qubit":
                {
                    int k = 0;
                    var r = UnitaryLibrary.DiamondDistanceOneQubit(new Mat2F(ToF(Take(a, ref k, 8))), new Mat2F(ToF(Take(a, ref k, 8))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_overlap":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalOverlap(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_process_fidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalProcessFidelity(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "canonical_average_gate_infidelity":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CanonicalAverageGateInfidelity(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "three_cnot_angles":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ThreeCnotAngles(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "three_cnot_circuit":
                {
                    int k = 0;
                    var r = UnitaryLibrary.ThreeCnotCircuit(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "synthesize":
                {
                    int k = 0;
                    var r = UnitaryLibrary.Synthesize(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "mirror_weyl_coordinates":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MirrorWeylCoordinates(new Mat4F(ToF(Take(a, ref k, 32))));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "mirror_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.MirrorFromWeyl(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cnot_count_from_weyl":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CnotCountFromWeyl(ToF(Take(a, ref k, 3)), (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "cnot_count":
                {
                    int k = 0;
                    var r = UnitaryLibrary.CnotCount(new Mat4F(ToF(Take(a, ref k, 32))), (float)a[k++]);
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "is_perfect_entangler":
                {
                    int k = 0;
                    var r = UnitaryLibrary.IsPerfectEntangler(ToF(Take(a, ref k, 3)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            case "diamond_distance_from_phases":
                {
                    int k = 0;
                    var r = UnitaryLibrary.DiamondDistanceFromPhases(ToF(Slice(a, ref k, true, d)));
                    Done(k, a.Length, fn);
                    return Flat(r);
                }
            default:
                throw new InvalidOperationException("no C# method for " + fn);
        }
    }
}
