<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_unitary.h.
declare(strict_types=1);

namespace RiceMath\Unitary;

use FFI;

/** The functions of the ricemath-unitary C library. */
final class Unitary
{
    /** The input kinds of each function (the float form takes the same kinds). */
    public const SIGNATURES = [
        'rx' => ['float'],
        'ry' => ['float'],
        'rz' => ['float'],
        'u3' => ['float', 'float', 'float'],
        'canonical_gate' => ['float', 'float', 'float'],
        'kron' => ['mat2', 'mat2'],
        'zyz_angles' => ['mat2'],
        'u3_angles' => ['mat2'],
        'zxz_angles' => ['mat2'],
        'magic_basis' => ['mat4'],
        'from_magic_basis' => ['mat4'],
        'symmetric_unitary_eigen' => ['mat4'],
        'weyl_chamber' => ['vec:4'],
        'weyl_coordinates' => ['mat4'],
        'makhlin_invariants' => ['mat4'],
        'makhlin_from_weyl' => ['vec:3'],
        'kak_decompose' => ['mat4'],
        'kron_factor' => ['mat4'],
        'unitarity_defect' => ['int', 'complexes'],
        'trace_overlap' => ['int', 'complexes', 'complexes'],
        'process_fidelity' => ['int', 'complexes', 'complexes'],
        'average_gate_fidelity' => ['int', 'complexes', 'complexes'],
        'average_gate_infidelity' => ['int', 'complexes', 'complexes'],
        'frobenius_distance' => ['int', 'complexes', 'complexes'],
        'phase_invariant_distance' => ['int', 'complexes', 'complexes'],
        'special_unitary' => ['mat4'],
        'xyx_angles' => ['mat2'],
        'xzx_angles' => ['mat2'],
        'yzy_angles' => ['mat2'],
        'zsx_angles' => ['mat2'],
        'psx_angles' => ['mat2'],
        'rxx' => ['float'],
        'ryy' => ['float'],
        'rzz' => ['float'],
        'cphase' => ['float'],
        'fsim' => ['float', 'float'],
        'controlled' => ['mat2'],
        'entangling_power_from_weyl' => ['vec:3'],
        'entangling_power' => ['mat4'],
        'locally_equivalent' => ['mat4', 'mat4', 'float'],
        'operator_schmidt_from_weyl' => ['vec:3'],
        'operator_entanglement_from_weyl' => ['vec:3'],
        'operator_entanglement' => ['mat4'],
        'diamond_distance_one_qubit' => ['mat2', 'mat2'],
        'canonical_overlap' => ['vec:3', 'vec:3'],
        'canonical_process_fidelity' => ['vec:3', 'vec:3'],
        'canonical_average_gate_infidelity' => ['vec:3', 'vec:3'],
        'three_cnot_angles' => ['vec:3'],
        'three_cnot_circuit' => ['vec:3'],
        'synthesize' => ['mat4'],
        'mirror_weyl_coordinates' => ['mat4'],
        'mirror_from_weyl' => ['vec:3'],
        'cnot_count_from_weyl' => ['vec:3', 'float'],
        'cnot_count' => ['mat4', 'float'],
        'is_perfect_entangler' => ['vec:3'],
        'diamond_distance_from_phases' => ['list'],
    ];

    /** Return the version text of the C library. */
    public static function version(): string
    {
        return Library::ffi()->rm_unitary_version();
    }

    /** Builds the gate that turns one qubit about the X axis by an angle that you give. */
    public static function rx(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rx($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the gate that turns one qubit about the X axis by an angle that you give. */
    public static function rxF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rx_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the gate that turns one qubit about the Y axis by an angle that you give. */
    public static function ry(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_ry($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the gate that turns one qubit about the Y axis by an angle that you give. */
    public static function ryF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_ry_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the gate that turns one qubit about the Z axis by an angle that you give. */
    public static function rz(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rz($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the gate that turns one qubit about the Z axis by an angle that you give. */
    public static function rzF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rz_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds any one-qubit gate from three angles. */
    public static function u3(float $theta, float $phi, float $lambda): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_u3($theta, $phi, $lambda, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds any one-qubit gate from three angles. */
    public static function u3F32(float $theta, float $phi, float $lambda): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat2_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_u3_f32($theta, $phi, $lambda, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 2);
    }

    /** Builds the core part of a two-qubit gate from three numbers. */
    public static function canonicalGate(float $a, float $b, float $c): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_gate($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the core part of a two-qubit gate from three numbers. */
    public static function canonicalGateF32(float $a, float $b, float $c): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_gate_f32($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Puts two one-qubit gates side by side and gives one two-qubit gate. */
    public static function kron(Matrix $a, Matrix $b): Matrix
    {
        $ffi = Library::ffi();
        $a_c = Marshal::mat($ffi, 'rm_unitary_mat2', $a, 2, 'a', 0);
        $b_c = Marshal::mat($ffi, 'rm_unitary_mat2', $b, 2, 'b', 1);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kron(FFI::addr($a_c), FFI::addr($b_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Puts two one-qubit gates side by side and gives one two-qubit gate. */
    public static function kronF32(Matrix $a, Matrix $b): Matrix
    {
        $ffi = Library::ffi();
        $a_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $a, 2, 'a', 0);
        $b_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $b, 2, 'b', 1);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kron_f32(FFI::addr($a_c), FFI::addr($b_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. */
    public static function zyzAngles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zyz_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. */
    public static function zyzAnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zyz_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Gives the three angles that you need for the `u3` gate to make the same gate. */
    public static function u3Angles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_u3_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Gives the three angles that you need for the `u3` gate to make the same gate. */
    public static function u3AnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_u3_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. */
    public static function zxzAngles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zxz_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. */
    public static function zxzAnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zxz_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Writes a two-qubit gate in the magic basis. */
    public static function magicBasis(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_magic_basis(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Writes a two-qubit gate in the magic basis. */
    public static function magicBasisF32(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_magic_basis_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Takes a gate that is written in the magic basis and gives it back in the usual basis. */
    public static function fromMagicBasis(Matrix $y): Matrix
    {
        $ffi = Library::ffi();
        $y_c = Marshal::mat($ffi, 'rm_unitary_mat4', $y, 4, 'y', 0);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_from_magic_basis(FFI::addr($y_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Takes a gate that is written in the magic basis and gives it back in the usual basis. */
    public static function fromMagicBasisF32(Matrix $y): Matrix
    {
        $ffi = Library::ffi();
        $y_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $y, 4, 'y', 0);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_from_magic_basis_f32(FFI::addr($y_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Finds the hidden phases of a symmetric two-qubit matrix. */
    public static function symmetricUnitaryEigen(Matrix $m): SymmetricEigen
    {
        $ffi = Library::ffi();
        $m_c = Marshal::mat($ffi, 'rm_unitary_mat4', $m, 4, 'm', 0);
        $out = $ffi->new('rm_unitary_symmetric_eigen');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_symmetric_unitary_eigen(FFI::addr($m_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return SymmetricEigen::fromC($out);
    }

    /** Finds the hidden phases of a symmetric two-qubit matrix. */
    public static function symmetricUnitaryEigenF32(Matrix $m): SymmetricEigen
    {
        $ffi = Library::ffi();
        $m_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $m, 4, 'm', 0);
        $out = $ffi->new('rm_unitary_symmetric_eigen_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_symmetric_unitary_eigen_f32(FFI::addr($m_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return SymmetricEigen::fromC($out);
    }

    /** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. */
    public static function weylChamber(array $phases): ChamberReduction
    {
        $ffi = Library::ffi();
        $phases_c = Marshal::vec($ffi, 'double', $phases, 4, 'phases', 0);
        $out = $ffi->new('rm_unitary_chamber_reduction');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_weyl_chamber($phases_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return ChamberReduction::fromC($out);
    }

    /** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. */
    public static function weylChamberF32(array $phases): ChamberReduction
    {
        $ffi = Library::ffi();
        $phases_c = Marshal::vec($ffi, 'float', $phases, 4, 'phases', 0);
        $out = $ffi->new('rm_unitary_chamber_reduction_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_weyl_chamber_f32($phases_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return ChamberReduction::fromC($out);
    }

    /** Tells where a two-qubit gate is in the Weyl chamber. */
    public static function weylCoordinates(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_weyl_coordinates(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Tells where a two-qubit gate is in the Weyl chamber. */
    public static function weylCoordinatesF32(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_weyl_coordinates_f32(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. */
    public static function makhlinInvariants(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_makhlin_invariants(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. */
    public static function makhlinInvariantsF32(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_makhlin_invariants_f32(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. */
    public static function makhlinFromWeyl(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_makhlin_from_weyl($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. */
    public static function makhlinFromWeylF32(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_makhlin_from_weyl_f32($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. */
    public static function kakDecompose(Matrix $u): KakDecomposition
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_kak_decomposition');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kak_decompose(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return KakDecomposition::fromC($out);
    }

    /** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. */
    public static function kakDecomposeF32(Matrix $u): KakDecomposition
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_kak_decomposition_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kak_decompose_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return KakDecomposition::fromC($out);
    }

    /** Splits a two-qubit gate that does not entangle into its two one-qubit gates. */
    public static function kronFactor(Matrix $u): LocalFactors
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_local_factors');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kron_factor(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return LocalFactors::fromC($out);
    }

    /** Splits a two-qubit gate that does not entangle into its two one-qubit gates. */
    public static function kronFactorF32(Matrix $u): LocalFactors
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_local_factors_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_kron_factor_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return LocalFactors::fromC($out);
    }

    /** Tells you how far a matrix is from a valid gate. */
    public static function unitarityDefect(int $d, array $u): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_unitarity_defect($d, $u_c, $u_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells you how far a matrix is from a valid gate. */
    public static function unitarityDefectF32(int $d, array $u): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_unitarity_defect_f32($d, $u_c, $u_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives one complex number that tells how much two gates agree. */
    public static function traceOverlap(int $d, array $u, array $v): Complex
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('rm_unitary_complex');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_trace_overlap($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Complex::fromC($out);
    }

    /** Gives one complex number that tells how much two gates agree. */
    public static function traceOverlapF32(int $d, array $u, array $v): Complex
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('rm_unitary_complex_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_trace_overlap_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Complex::fromC($out);
    }

    /** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. */
    public static function processFidelity(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_process_fidelity($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. */
    public static function processFidelityF32(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_process_fidelity_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the average score of a real gate over all input states. */
    public static function averageGateFidelity(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_average_gate_fidelity($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the average score of a real gate over all input states. */
    public static function averageGateFidelityF32(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_average_gate_fidelity_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the size of the error of a real gate, as a number near 0 when the gate is good. */
    public static function averageGateInfidelity(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_average_gate_infidelity($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the size of the error of a real gate, as a number near 0 when the gate is good. */
    public static function averageGateInfidelityF32(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_average_gate_infidelity_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells you how far apart two gates are, as a plain distance. */
    public static function frobeniusDistance(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_frobenius_distance($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells you how far apart two gates are, as a plain distance. */
    public static function frobeniusDistanceF32(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_frobenius_distance_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells you how far apart two gates are, and it ignores the global phase. */
    public static function phaseInvariantDistance(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex', $v, 'v', 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_phase_invariant_distance($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells you how far apart two gates are, and it ignores the global phase. */
    public static function phaseInvariantDistanceF32(int $d, array $u, array $v): float
    {
        $ffi = Library::ffi();
        [$u_c, $u_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $u, 'u', 1);
        [$v_c, $v_n] = Marshal::complexes($ffi, 'rm_unitary_complex_f32', $v, 'v', 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_phase_invariant_distance_f32($d, $u_c, $u_n, $v_c, $v_n, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Removes the global phase of a two-qubit gate, so that its determinant is 1. */
    public static function specialUnitary(Matrix $u): SpecialUnitaryResult
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out_x = $ffi->new('rm_unitary_mat4');
        $out_g = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_special_unitary(FFI::addr($u_c), FFI::addr($out_x), FFI::addr($out_g), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new SpecialUnitaryResult(Matrix::fromC($out_x, 4), $out_g->cdata);
    }

    /** Removes the global phase of a two-qubit gate, so that its determinant is 1. */
    public static function specialUnitaryF32(Matrix $u): SpecialUnitaryResult
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out_x = $ffi->new('rm_unitary_mat4_f32');
        $out_g = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_special_unitary_f32(FFI::addr($u_c), FFI::addr($out_x), FFI::addr($out_g), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new SpecialUnitaryResult(Matrix::fromC($out_x, 4), $out_g->cdata);
    }

    /** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. */
    public static function xyxAngles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_xyx_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. */
    public static function xyxAnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_xyx_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase. */
    public static function xzxAngles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_xzx_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase. */
    public static function xzxAnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_xzx_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase. */
    public static function yzyAngles(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_yzy_angles(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase. */
    public static function yzyAnglesF32(Matrix $u): EulerAngles
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_euler_angles_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_yzy_angles_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return EulerAngles::fromC($out);
    }

    /** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. */
    public static function zsxAngles(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('double[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zsx_angles(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. */
    public static function zsxAnglesF32(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('float[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_zsx_angles_f32(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). */
    public static function psxAngles(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('double[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_psx_angles(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). */
    public static function psxAnglesF32(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('float[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_psx_angles_f32(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give. */
    public static function rxx(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rxx($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give. */
    public static function rxxF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rxx_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give. */
    public static function ryy(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_ryy($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give. */
    public static function ryyF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_ryy_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give. */
    public static function rzz(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rzz($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give. */
    public static function rzzF32(float $theta): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_rzz_f32($theta, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** cphase */
    public static function cphase(float $phi): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cphase($phi, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** cphase_f32 */
    public static function cphaseF32(float $phi): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cphase_f32($phi, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. */
    public static function fsim(float $theta, float $phi): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_fsim($theta, $phi, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. */
    public static function fsimF32(float $theta, float $phi): Matrix
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_fsim_f32($theta, $phi, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1. */
    public static function controlled(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_controlled(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1. */
    public static function controlledF32(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_controlled_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind). */
    public static function entanglingPowerFromWeyl(array $c): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_entangling_power_from_weyl($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind). */
    public static function entanglingPowerFromWeylF32(array $c): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_entangling_power_from_weyl_f32($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how much a two-qubit gate entangles the qubits. */
    public static function entanglingPower(Matrix $u): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_entangling_power(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how much a two-qubit gate entangles the qubits. */
    public static function entanglingPowerF32(Matrix $u): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_entangling_power_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after. */
    public static function locallyEquivalent(Matrix $u, Matrix $v, float $tol): bool
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $v_c = Marshal::mat($ffi, 'rm_unitary_mat4', $v, 4, 'v', 1);
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_locally_equivalent(FFI::addr($u_c), FFI::addr($v_c), $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata !== 0;
    }

    /** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after. */
    public static function locallyEquivalentF32(Matrix $u, Matrix $v, float $tol): bool
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $v_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $v, 4, 'v', 1);
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_locally_equivalent_f32(FFI::addr($u_c), FFI::addr($v_c), $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata !== 0;
    }

    /** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. */
    public static function operatorSchmidtFromWeyl(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_schmidt_from_weyl($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. */
    public static function operatorSchmidtFromWeylF32(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float[4]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_schmidt_from_weyl_f32($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 4);
    }

    /** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. */
    public static function operatorEntanglementFromWeyl(array $c): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_entanglement_from_weyl($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. */
    public static function operatorEntanglementFromWeylF32(array $c): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_entanglement_from_weyl_f32($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the operator entanglement of a two-qubit gate. */
    public static function operatorEntanglement(Matrix $u): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_entanglement(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the operator entanglement of a two-qubit gate. */
    public static function operatorEntanglementF32(Matrix $u): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_operator_entanglement_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. */
    public static function diamondDistanceOneQubit(Matrix $u, Matrix $v): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2', $u, 2, 'u', 0);
        $v_c = Marshal::mat($ffi, 'rm_unitary_mat2', $v, 2, 'v', 1);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_diamond_distance_one_qubit(FFI::addr($u_c), FFI::addr($v_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. */
    public static function diamondDistanceOneQubitF32(Matrix $u, Matrix $v): float
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $u, 2, 'u', 0);
        $v_c = Marshal::mat($ffi, 'rm_unitary_mat2_f32', $v, 2, 'v', 1);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_diamond_distance_one_qubit_f32(FFI::addr($u_c), FFI::addr($v_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates. */
    public static function canonicalOverlap(array $c, array $e): Complex
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'double', $e, 3, 'e', 1);
        $out = $ffi->new('rm_unitary_complex');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_overlap($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Complex::fromC($out);
    }

    /** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates. */
    public static function canonicalOverlapF32(array $c, array $e): Complex
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'float', $e, 3, 'e', 1);
        $out = $ffi->new('rm_unitary_complex_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_overlap_f32($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Complex::fromC($out);
    }

    /** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1. */
    public static function canonicalProcessFidelity(array $c, array $e): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'double', $e, 3, 'e', 1);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_process_fidelity($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1. */
    public static function canonicalProcessFidelityF32(array $c, array $e): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'float', $e, 3, 'e', 1);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_process_fidelity_f32($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. */
    public static function canonicalAverageGateInfidelity(array $c, array $e): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'double', $e, 3, 'e', 1);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_average_gate_infidelity($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. */
    public static function canonicalAverageGateInfidelityF32(array $c, array $e): float
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $e_c = Marshal::vec($ffi, 'float', $e, 3, 'e', 1);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_canonical_average_gate_infidelity_f32($c_c, $e_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give. */
    public static function threeCnotAngles(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_three_cnot_angles($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give. */
    public static function threeCnotAnglesF32(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_three_cnot_angles_f32($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Builds the matrix of the three-CNOT circuit from its three angles. */
    public static function threeCnotCircuit(array $angles): Matrix
    {
        $ffi = Library::ffi();
        $angles_c = Marshal::vec($ffi, 'double', $angles, 3, 'angles', 0);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_three_cnot_circuit($angles_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Builds the matrix of the three-CNOT circuit from its three angles. */
    public static function threeCnotCircuitF32(array $angles): Matrix
    {
        $ffi = Library::ffi();
        $angles_c = Marshal::vec($ffi, 'float', $angles, 3, 'angles', 0);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_three_cnot_circuit_f32($angles_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. */
    public static function synthesize(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_synthesize(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. */
    public static function synthesizeF32(Matrix $u): Matrix
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('rm_unitary_mat4_f32');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_synthesize_f32(FFI::addr($u_c), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Matrix::fromC($out, 4);
    }

    /** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate). */
    public static function mirrorWeylCoordinates(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_mirror_weyl_coordinates(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate). */
    public static function mirrorWeylCoordinatesF32(Matrix $u): array
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_mirror_weyl_coordinates_f32(FFI::addr($u_c), $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate. */
    public static function mirrorFromWeyl(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_mirror_from_weyl($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate. */
    public static function mirrorFromWeylF32(array $c): array
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_mirror_from_weyl_f32($c_c, $out, FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Marshal::floats($out, 3);
    }

    /** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates. */
    public static function cnotCountFromWeyl(array $c, float $tol): int
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cnot_count_from_weyl($c_c, $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates. */
    public static function cnotCountFromWeylF32(array $c, float $tol): int
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cnot_count_from_weyl_f32($c_c, $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how many CNOT gates a two-qubit gate needs (0 to 3). */
    public static function cnotCount(Matrix $u, float $tol): int
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4', $u, 4, 'u', 0);
        $out = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cnot_count(FFI::addr($u_c), $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells how many CNOT gates a two-qubit gate needs (0 to 3). */
    public static function cnotCountF32(Matrix $u, float $tol): int
    {
        $ffi = Library::ffi();
        $u_c = Marshal::mat($ffi, 'rm_unitary_mat4_f32', $u, 4, 'u', 0);
        $out = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_cnot_count_f32(FFI::addr($u_c), $tol, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates. */
    public static function isPerfectEntangler(array $c): bool
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'double', $c, 3, 'c', 0);
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_is_perfect_entangler($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata !== 0;
    }

    /** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates. */
    public static function isPerfectEntanglerF32(array $c): bool
    {
        $ffi = Library::ffi();
        $c_c = Marshal::vec($ffi, 'float', $c, 3, 'c', 0);
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_is_perfect_entangler_f32($c_c, FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata !== 0;
    }

    /** Gives the diamond distance between a gate and the identity from the eigenphases of the gate. */
    public static function diamondDistanceFromPhases(array $phases): float
    {
        $ffi = Library::ffi();
        $phases_c = Marshal::vec($ffi, 'double', $phases, null, 'phases', 0);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_diamond_distance_from_phases($phases_c, count($phases), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }

    /** Gives the diamond distance between a gate and the identity from the eigenphases of the gate. */
    public static function diamondDistanceFromPhasesF32(array $phases): float
    {
        $ffi = Library::ffi();
        $phases_c = Marshal::vec($ffi, 'float', $phases, null, 'phases', 0);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_unitary_error_detail');
        $status = $ffi->rm_unitary_diamond_distance_from_phases_f32($phases_c, count($phases), FFI::addr($out), FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return $out->cdata;
    }
}
