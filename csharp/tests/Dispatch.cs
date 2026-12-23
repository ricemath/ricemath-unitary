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
                var r = Unitary.Rx(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "ry":
            {
                int k = 0;
                var r = Unitary.Ry(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rz":
            {
                int k = 0;
                var r = Unitary.Rz(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "u3":
            {
                int k = 0;
                var r = Unitary.U3(a[k++], a[k++], a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_gate":
            {
                int k = 0;
                var r = Unitary.CanonicalGate(a[k++], a[k++], a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kron":
            {
                int k = 0;
                var r = Unitary.Kron(new Mat2(Take(a, ref k, 8)), new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zyz_angles":
            {
                int k = 0;
                var r = Unitary.ZyzAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "u3_angles":
            {
                int k = 0;
                var r = Unitary.U3Angles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zxz_angles":
            {
                int k = 0;
                var r = Unitary.ZxzAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "magic_basis":
            {
                int k = 0;
                var r = Unitary.MagicBasis(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "from_magic_basis":
            {
                int k = 0;
                var r = Unitary.FromMagicBasis(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "symmetric_unitary_eigen":
            {
                int k = 0;
                var r = Unitary.SymmetricUnitaryEigen(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "weyl_chamber":
            {
                int k = 0;
                var r = Unitary.WeylChamber(Take(a, ref k, 4));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "weyl_coordinates":
            {
                int k = 0;
                var r = Unitary.WeylCoordinates(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "makhlin_invariants":
            {
                int k = 0;
                var r = Unitary.MakhlinInvariants(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "makhlin_from_weyl":
            {
                int k = 0;
                var r = Unitary.MakhlinFromWeyl(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kak_decompose":
            {
                int k = 0;
                var r = Unitary.KakDecompose(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kron_factor":
            {
                int k = 0;
                var r = Unitary.KronFactor(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "unitarity_defect":
            {
                int k = 0;
                var r = Unitary.UnitarityDefect(d, Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "trace_overlap":
            {
                int k = 0;
                var r = Unitary.TraceOverlap(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "process_fidelity":
            {
                int k = 0;
                var r = Unitary.ProcessFidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "average_gate_fidelity":
            {
                int k = 0;
                var r = Unitary.AverageGateFidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "average_gate_infidelity":
            {
                int k = 0;
                var r = Unitary.AverageGateInfidelity(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "frobenius_distance":
            {
                int k = 0;
                var r = Unitary.FrobeniusDistance(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "phase_invariant_distance":
            {
                int k = 0;
                var r = Unitary.PhaseInvariantDistance(d, Slice(a, ref k, false, d), Slice(a, ref k, true, d));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "special_unitary":
            {
                int k = 0;
                var r = Unitary.SpecialUnitary(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "xyx_angles":
            {
                int k = 0;
                var r = Unitary.XyxAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "xzx_angles":
            {
                int k = 0;
                var r = Unitary.XzxAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "yzy_angles":
            {
                int k = 0;
                var r = Unitary.YzyAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zsx_angles":
            {
                int k = 0;
                var r = Unitary.ZsxAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "psx_angles":
            {
                int k = 0;
                var r = Unitary.PsxAngles(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rxx":
            {
                int k = 0;
                var r = Unitary.Rxx(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "ryy":
            {
                int k = 0;
                var r = Unitary.Ryy(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rzz":
            {
                int k = 0;
                var r = Unitary.Rzz(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cphase":
            {
                int k = 0;
                var r = Unitary.Cphase(a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "fsim":
            {
                int k = 0;
                var r = Unitary.Fsim(a[k++], a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "controlled":
            {
                int k = 0;
                var r = Unitary.Controlled(new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "entangling_power_from_weyl":
            {
                int k = 0;
                var r = Unitary.EntanglingPowerFromWeyl(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "entangling_power":
            {
                int k = 0;
                var r = Unitary.EntanglingPower(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "locally_equivalent":
            {
                int k = 0;
                var r = Unitary.LocallyEquivalent(new Mat4(Take(a, ref k, 32)), new Mat4(Take(a, ref k, 32)), a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_schmidt_from_weyl":
            {
                int k = 0;
                var r = Unitary.OperatorSchmidtFromWeyl(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_entanglement_from_weyl":
            {
                int k = 0;
                var r = Unitary.OperatorEntanglementFromWeyl(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_entanglement":
            {
                int k = 0;
                var r = Unitary.OperatorEntanglement(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "diamond_distance_one_qubit":
            {
                int k = 0;
                var r = Unitary.DiamondDistanceOneQubit(new Mat2(Take(a, ref k, 8)), new Mat2(Take(a, ref k, 8)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_overlap":
            {
                int k = 0;
                var r = Unitary.CanonicalOverlap(Take(a, ref k, 3), Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_process_fidelity":
            {
                int k = 0;
                var r = Unitary.CanonicalProcessFidelity(Take(a, ref k, 3), Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_average_gate_infidelity":
            {
                int k = 0;
                var r = Unitary.CanonicalAverageGateInfidelity(Take(a, ref k, 3), Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "three_cnot_angles":
            {
                int k = 0;
                var r = Unitary.ThreeCnotAngles(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "three_cnot_circuit":
            {
                int k = 0;
                var r = Unitary.ThreeCnotCircuit(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "synthesize":
            {
                int k = 0;
                var r = Unitary.Synthesize(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "mirror_weyl_coordinates":
            {
                int k = 0;
                var r = Unitary.MirrorWeylCoordinates(new Mat4(Take(a, ref k, 32)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "mirror_from_weyl":
            {
                int k = 0;
                var r = Unitary.MirrorFromWeyl(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cnot_count_from_weyl":
            {
                int k = 0;
                var r = Unitary.CnotCountFromWeyl(Take(a, ref k, 3), a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cnot_count":
            {
                int k = 0;
                var r = Unitary.CnotCount(new Mat4(Take(a, ref k, 32)), a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "is_perfect_entangler":
            {
                int k = 0;
                var r = Unitary.IsPerfectEntangler(Take(a, ref k, 3));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "diamond_distance_from_phases":
            {
                int k = 0;
                var r = Unitary.DiamondDistanceFromPhases(Slice(a, ref k, true, d));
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
                var r = Unitary.Rx((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "ry":
            {
                int k = 0;
                var r = Unitary.Ry((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rz":
            {
                int k = 0;
                var r = Unitary.Rz((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "u3":
            {
                int k = 0;
                var r = Unitary.U3((float)a[k++], (float)a[k++], (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_gate":
            {
                int k = 0;
                var r = Unitary.CanonicalGate((float)a[k++], (float)a[k++], (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kron":
            {
                int k = 0;
                var r = Unitary.Kron(new Mat2F(ToF(Take(a, ref k, 8))), new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zyz_angles":
            {
                int k = 0;
                var r = Unitary.ZyzAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "u3_angles":
            {
                int k = 0;
                var r = Unitary.U3Angles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zxz_angles":
            {
                int k = 0;
                var r = Unitary.ZxzAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "magic_basis":
            {
                int k = 0;
                var r = Unitary.MagicBasis(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "from_magic_basis":
            {
                int k = 0;
                var r = Unitary.FromMagicBasis(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "symmetric_unitary_eigen":
            {
                int k = 0;
                var r = Unitary.SymmetricUnitaryEigen(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "weyl_chamber":
            {
                int k = 0;
                var r = Unitary.WeylChamber(ToF(Take(a, ref k, 4)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "weyl_coordinates":
            {
                int k = 0;
                var r = Unitary.WeylCoordinates(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "makhlin_invariants":
            {
                int k = 0;
                var r = Unitary.MakhlinInvariants(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "makhlin_from_weyl":
            {
                int k = 0;
                var r = Unitary.MakhlinFromWeyl(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kak_decompose":
            {
                int k = 0;
                var r = Unitary.KakDecompose(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "kron_factor":
            {
                int k = 0;
                var r = Unitary.KronFactor(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "unitarity_defect":
            {
                int k = 0;
                var r = Unitary.UnitarityDefect(d, ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "trace_overlap":
            {
                int k = 0;
                var r = Unitary.TraceOverlap(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "process_fidelity":
            {
                int k = 0;
                var r = Unitary.ProcessFidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "average_gate_fidelity":
            {
                int k = 0;
                var r = Unitary.AverageGateFidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "average_gate_infidelity":
            {
                int k = 0;
                var r = Unitary.AverageGateInfidelity(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "frobenius_distance":
            {
                int k = 0;
                var r = Unitary.FrobeniusDistance(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "phase_invariant_distance":
            {
                int k = 0;
                var r = Unitary.PhaseInvariantDistance(d, ToF(Slice(a, ref k, false, d)), ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "special_unitary":
            {
                int k = 0;
                var r = Unitary.SpecialUnitary(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "xyx_angles":
            {
                int k = 0;
                var r = Unitary.XyxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "xzx_angles":
            {
                int k = 0;
                var r = Unitary.XzxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "yzy_angles":
            {
                int k = 0;
                var r = Unitary.YzyAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "zsx_angles":
            {
                int k = 0;
                var r = Unitary.ZsxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "psx_angles":
            {
                int k = 0;
                var r = Unitary.PsxAngles(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rxx":
            {
                int k = 0;
                var r = Unitary.Rxx((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "ryy":
            {
                int k = 0;
                var r = Unitary.Ryy((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "rzz":
            {
                int k = 0;
                var r = Unitary.Rzz((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cphase":
            {
                int k = 0;
                var r = Unitary.Cphase((float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "fsim":
            {
                int k = 0;
                var r = Unitary.Fsim((float)a[k++], (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "controlled":
            {
                int k = 0;
                var r = Unitary.Controlled(new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "entangling_power_from_weyl":
            {
                int k = 0;
                var r = Unitary.EntanglingPowerFromWeyl(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "entangling_power":
            {
                int k = 0;
                var r = Unitary.EntanglingPower(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "locally_equivalent":
            {
                int k = 0;
                var r = Unitary.LocallyEquivalent(new Mat4F(ToF(Take(a, ref k, 32))), new Mat4F(ToF(Take(a, ref k, 32))), (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_schmidt_from_weyl":
            {
                int k = 0;
                var r = Unitary.OperatorSchmidtFromWeyl(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_entanglement_from_weyl":
            {
                int k = 0;
                var r = Unitary.OperatorEntanglementFromWeyl(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "operator_entanglement":
            {
                int k = 0;
                var r = Unitary.OperatorEntanglement(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "diamond_distance_one_qubit":
            {
                int k = 0;
                var r = Unitary.DiamondDistanceOneQubit(new Mat2F(ToF(Take(a, ref k, 8))), new Mat2F(ToF(Take(a, ref k, 8))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_overlap":
            {
                int k = 0;
                var r = Unitary.CanonicalOverlap(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_process_fidelity":
            {
                int k = 0;
                var r = Unitary.CanonicalProcessFidelity(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "canonical_average_gate_infidelity":
            {
                int k = 0;
                var r = Unitary.CanonicalAverageGateInfidelity(ToF(Take(a, ref k, 3)), ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "three_cnot_angles":
            {
                int k = 0;
                var r = Unitary.ThreeCnotAngles(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "three_cnot_circuit":
            {
                int k = 0;
                var r = Unitary.ThreeCnotCircuit(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "synthesize":
            {
                int k = 0;
                var r = Unitary.Synthesize(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "mirror_weyl_coordinates":
            {
                int k = 0;
                var r = Unitary.MirrorWeylCoordinates(new Mat4F(ToF(Take(a, ref k, 32))));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "mirror_from_weyl":
            {
                int k = 0;
                var r = Unitary.MirrorFromWeyl(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cnot_count_from_weyl":
            {
                int k = 0;
                var r = Unitary.CnotCountFromWeyl(ToF(Take(a, ref k, 3)), (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "cnot_count":
            {
                int k = 0;
                var r = Unitary.CnotCount(new Mat4F(ToF(Take(a, ref k, 32))), (float)a[k++]);
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "is_perfect_entangler":
            {
                int k = 0;
                var r = Unitary.IsPerfectEntangler(ToF(Take(a, ref k, 3)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            case "diamond_distance_from_phases":
            {
                int k = 0;
                var r = Unitary.DiamondDistanceFromPhases(ToF(Slice(a, ref k, true, d)));
                Done(k, a.Length, fn);
                return Flat(r);
            }
            default:
                throw new InvalidOperationException("no C# method for " + fn);
        }
    }
}
