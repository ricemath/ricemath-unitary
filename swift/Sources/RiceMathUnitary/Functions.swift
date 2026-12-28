// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_unitary.h.
import CRiceMathUnitary

/// Builds the gate that turns one qubit about the X axis by an angle that you give.
public func rx(_ theta: Double) throws -> Mat2 {
    var out = rm_unitary_mat2()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rx(theta, &out, &detail)
    try check(status, detail)
    return Mat2(raw: readNumbers(out, as: Double.self, count: 8))
}

/// Builds the gate that turns one qubit about the X axis by an angle that you give.
public func rx(_ theta: Float) throws -> Mat2F {
    var out = rm_unitary_mat2_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rx_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat2F(raw: readNumbers(out, as: Float.self, count: 8))
}

/// Builds the gate that turns one qubit about the Y axis by an angle that you give.
public func ry(_ theta: Double) throws -> Mat2 {
    var out = rm_unitary_mat2()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_ry(theta, &out, &detail)
    try check(status, detail)
    return Mat2(raw: readNumbers(out, as: Double.self, count: 8))
}

/// Builds the gate that turns one qubit about the Y axis by an angle that you give.
public func ry(_ theta: Float) throws -> Mat2F {
    var out = rm_unitary_mat2_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_ry_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat2F(raw: readNumbers(out, as: Float.self, count: 8))
}

/// Builds the gate that turns one qubit about the Z axis by an angle that you give.
public func rz(_ theta: Double) throws -> Mat2 {
    var out = rm_unitary_mat2()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rz(theta, &out, &detail)
    try check(status, detail)
    return Mat2(raw: readNumbers(out, as: Double.self, count: 8))
}

/// Builds the gate that turns one qubit about the Z axis by an angle that you give.
public func rz(_ theta: Float) throws -> Mat2F {
    var out = rm_unitary_mat2_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rz_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat2F(raw: readNumbers(out, as: Float.self, count: 8))
}

/// Builds any one-qubit gate from three angles.
public func u3(_ theta: Double, _ phi: Double, _ lambda: Double) throws -> Mat2 {
    var out = rm_unitary_mat2()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_u3(theta, phi, lambda, &out, &detail)
    try check(status, detail)
    return Mat2(raw: readNumbers(out, as: Double.self, count: 8))
}

/// Builds any one-qubit gate from three angles.
public func u3(_ theta: Float, _ phi: Float, _ lambda: Float) throws -> Mat2F {
    var out = rm_unitary_mat2_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_u3_f32(theta, phi, lambda, &out, &detail)
    try check(status, detail)
    return Mat2F(raw: readNumbers(out, as: Float.self, count: 8))
}

/// Builds the core part of a two-qubit gate from three numbers.
public func canonicalGate(_ a: Double, _ b: Double, _ c: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_gate(a, b, c, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the core part of a two-qubit gate from three numbers.
public func canonicalGate(_ a: Float, _ b: Float, _ c: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_gate_f32(a, b, c, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Puts two one-qubit gates side by side and gives one two-qubit gate.
public func kron(_ a: Mat2, _ b: Mat2) throws -> Mat4 {
    var aC = makeStruct(rm_unitary_mat2(), a.data)
    var bC = makeStruct(rm_unitary_mat2(), b.data)
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kron(&aC, &bC, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Puts two one-qubit gates side by side and gives one two-qubit gate.
public func kron(_ a: Mat2F, _ b: Mat2F) throws -> Mat4F {
    var aC = makeStruct(rm_unitary_mat2_f32(), a.data)
    var bC = makeStruct(rm_unitary_mat2_f32(), b.data)
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kron_f32(&aC, &bC, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z.
public func zyzAngles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zyz_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z.
public func zyzAngles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zyz_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Gives the three angles that you need for the `u3` gate to make the same gate.
public func u3Angles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_u3_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Gives the three angles that you need for the `u3` gate to make the same gate.
public func u3Angles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_u3_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z.
public func zxzAngles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zxz_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z.
public func zxzAngles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zxz_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Writes a two-qubit gate in the magic basis.
public func magicBasis(_ u: Mat4) throws -> Mat4 {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_magic_basis(&uC, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Writes a two-qubit gate in the magic basis.
public func magicBasis(_ u: Mat4F) throws -> Mat4F {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_magic_basis_f32(&uC, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Takes a gate that is written in the magic basis and gives it back in the usual basis.
public func fromMagicBasis(_ y: Mat4) throws -> Mat4 {
    var yC = makeStruct(rm_unitary_mat4(), y.data)
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_from_magic_basis(&yC, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Takes a gate that is written in the magic basis and gives it back in the usual basis.
public func fromMagicBasis(_ y: Mat4F) throws -> Mat4F {
    var yC = makeStruct(rm_unitary_mat4_f32(), y.data)
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_from_magic_basis_f32(&yC, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Finds the hidden phases of a symmetric two-qubit matrix.
public func symmetricUnitaryEigen(_ m: Mat4) throws -> SymmetricEigen {
    var mC = makeStruct(rm_unitary_mat4(), m.data)
    var out = rm_unitary_symmetric_eigen()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_symmetric_unitary_eigen(&mC, &out, &detail)
    try check(status, detail)
    return SymmetricEigen(raw: readNumbers(out, as: Double.self, count: 20))
}

/// Finds the hidden phases of a symmetric two-qubit matrix.
public func symmetricUnitaryEigen(_ m: Mat4F) throws -> SymmetricEigenF {
    var mC = makeStruct(rm_unitary_mat4_f32(), m.data)
    var out = rm_unitary_symmetric_eigen_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_symmetric_unitary_eigen_f32(&mC, &out, &detail)
    try check(status, detail)
    return SymmetricEigenF(raw: readNumbers(out, as: Float.self, count: 20))
}

/// Moves four phases into the Weyl chamber and gives the three coordinates of the gate.
public func weylChamber(_ phases: [Double]) throws -> ChamberReduction {
    try needCount(phases, 4, "phases")
    var out = rm_unitary_chamber_reduction()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_weyl_chamber(phases, &out, &detail)
    try check(status, detail)
    return ChamberReduction(raw: readNumbers(out, as: Double.self, count: 10), moves: readMoves(out.moves, count: Int(out.count)))
}

/// Moves four phases into the Weyl chamber and gives the three coordinates of the gate.
public func weylChamber(_ phases: [Float]) throws -> ChamberReductionF {
    try needCount(phases, 4, "phases")
    var out = rm_unitary_chamber_reduction_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_weyl_chamber_f32(phases, &out, &detail)
    try check(status, detail)
    return ChamberReductionF(raw: readNumbers(out, as: Float.self, count: 10), moves: readMoves(out.moves, count: Int(out.count)))
}

/// Tells where a two-qubit gate is in the Weyl chamber.
public func weylCoordinates(_ u: Mat4) throws -> [Double] {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_weyl_coordinates(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells where a two-qubit gate is in the Weyl chamber.
public func weylCoordinates(_ u: Mat4F) throws -> [Float] {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_weyl_coordinates_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference.
public func makhlinInvariants(_ u: Mat4) throws -> [Double] {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_makhlin_invariants(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference.
public func makhlinInvariants(_ u: Mat4F) throws -> [Float] {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_makhlin_invariants_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Turns the three Weyl coordinates of a gate into its three Makhlin numbers.
public func makhlinFromWeyl(_ c: [Double]) throws -> [Double] {
    try needCount(c, 3, "c")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_makhlin_from_weyl(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Turns the three Weyl coordinates of a gate into its three Makhlin numbers.
public func makhlinFromWeyl(_ c: [Float]) throws -> [Float] {
    try needCount(c, 3, "c")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_makhlin_from_weyl_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Splits any two-qubit gate into four one-qubit gates, one core part and a global phase.
public func kakDecompose(_ u: Mat4) throws -> KakDecomposition {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = rm_unitary_kak_decomposition()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kak_decompose(&uC, &out, &detail)
    try check(status, detail)
    return KakDecomposition(raw: readNumbers(out, as: Double.self, count: 36))
}

/// Splits any two-qubit gate into four one-qubit gates, one core part and a global phase.
public func kakDecompose(_ u: Mat4F) throws -> KakDecompositionF {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = rm_unitary_kak_decomposition_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kak_decompose_f32(&uC, &out, &detail)
    try check(status, detail)
    return KakDecompositionF(raw: readNumbers(out, as: Float.self, count: 36))
}

/// Splits a two-qubit gate that does not entangle into its two one-qubit gates.
public func kronFactor(_ u: Mat4) throws -> LocalFactors {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = rm_unitary_local_factors()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kron_factor(&uC, &out, &detail)
    try check(status, detail)
    return LocalFactors(raw: readNumbers(out, as: Double.self, count: 17))
}

/// Splits a two-qubit gate that does not entangle into its two one-qubit gates.
public func kronFactor(_ u: Mat4F) throws -> LocalFactorsF {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = rm_unitary_local_factors_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_kron_factor_f32(&uC, &out, &detail)
    try check(status, detail)
    return LocalFactorsF(raw: readNumbers(out, as: Float.self, count: 17))
}

/// Tells you how far a matrix is from a valid gate.
public func unitarityDefect(_ d: Int, _ u: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_unitarity_defect(d, uC, uC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells you how far a matrix is from a valid gate.
public func unitarityDefect(_ d: Int, _ u: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_unitarity_defect_f32(d, uC, uC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives one complex number that tells how much two gates agree.
public func traceOverlap(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Complex {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out = rm_unitary_complex()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_trace_overlap(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return Complex(raw: readNumbers(out, as: Double.self, count: 2))
}

/// Gives one complex number that tells how much two gates agree.
public func traceOverlap(_ d: Int, _ u: [Float], _ v: [Float]) throws -> ComplexF {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out = rm_unitary_complex_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_trace_overlap_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return ComplexF(raw: readNumbers(out, as: Float.self, count: 2))
}

/// Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1.
public func processFidelity(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_process_fidelity(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1.
public func processFidelity(_ d: Int, _ u: [Float], _ v: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_process_fidelity_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the average score of a real gate over all input states.
public func averageGateFidelity(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_average_gate_fidelity(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the average score of a real gate over all input states.
public func averageGateFidelity(_ d: Int, _ u: [Float], _ v: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_average_gate_fidelity_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the size of the error of a real gate, as a number near 0 when the gate is good.
public func averageGateInfidelity(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_average_gate_infidelity(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the size of the error of a real gate, as a number near 0 when the gate is good.
public func averageGateInfidelity(_ d: Int, _ u: [Float], _ v: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_average_gate_infidelity_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells you how far apart two gates are, as a plain distance.
public func frobeniusDistance(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_frobenius_distance(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells you how far apart two gates are, as a plain distance.
public func frobeniusDistance(_ d: Int, _ u: [Float], _ v: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_frobenius_distance_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells you how far apart two gates are, and it ignores the global phase.
public func phaseInvariantDistance(_ d: Int, _ u: [Double], _ v: [Double]) throws -> Double {
    let uC = try pairs(u, "u")
    let vC = try pairs(v, "v")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_phase_invariant_distance(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells you how far apart two gates are, and it ignores the global phase.
public func phaseInvariantDistance(_ d: Int, _ u: [Float], _ v: [Float]) throws -> Float {
    let uC = try pairsF(u, "u")
    let vC = try pairsF(v, "v")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_phase_invariant_distance_f32(d, uC, uC.count, vC, vC.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Removes the global phase of a two-qubit gate, so that its determinant is 1.
public func specialUnitary(_ u: Mat4) throws -> SpecialUnitary {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var outX = rm_unitary_mat4()
    var outG: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_special_unitary(&uC, &outX, &outG, &detail)
    try check(status, detail)
    return SpecialUnitary(raw: readNumbers(outX, as: Double.self, count: 32) + [outG])
}

/// Removes the global phase of a two-qubit gate, so that its determinant is 1.
public func specialUnitary(_ u: Mat4F) throws -> SpecialUnitaryF {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var outX = rm_unitary_mat4_f32()
    var outG: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_special_unitary_f32(&uC, &outX, &outG, &detail)
    try check(status, detail)
    return SpecialUnitaryF(raw: readNumbers(outX, as: Float.self, count: 32) + [outG])
}

/// Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase.
public func xyxAngles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_xyx_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase.
public func xyxAngles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_xyx_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.
public func xzxAngles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_xzx_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.
public func xzxAngles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_xzx_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.
public func yzyAngles(_ u: Mat2) throws -> EulerAngles {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_euler_angles()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_yzy_angles(&uC, &out, &detail)
    try check(status, detail)
    return EulerAngles(raw: readNumbers(out, as: Double.self, count: 4))
}

/// Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.
public func yzyAngles(_ u: Mat2F) throws -> EulerAnglesF {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_euler_angles_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_yzy_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return EulerAnglesF(raw: readNumbers(out, as: Float.self, count: 4))
}

/// Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines.
public func zsxAngles(_ u: Mat2) throws -> [Double] {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = [Double](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zsx_angles(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines.
public func zsxAngles(_ u: Mat2F) throws -> [Float] {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = [Float](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_zsx_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX).
public func psxAngles(_ u: Mat2) throws -> [Double] {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = [Double](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_psx_angles(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX).
public func psxAngles(_ u: Mat2F) throws -> [Float] {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = [Float](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_psx_angles_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.
public func rxx(_ theta: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rxx(theta, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.
public func rxx(_ theta: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rxx_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.
public func ryy(_ theta: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_ryy(theta, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.
public func ryy(_ theta: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_ryy_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.
public func rzz(_ theta: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rzz(theta, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.
public func rzz(_ theta: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_rzz_f32(theta, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Calls rm_unitary_cphase.
public func cphase(_ phi: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cphase(phi, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Calls rm_unitary_cphase.
public func cphase(_ phi: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cphase_f32(phi, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase.
public func fsim(_ theta: Double, _ phi: Double) throws -> Mat4 {
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_fsim(theta, phi, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase.
public func fsim(_ theta: Float, _ phi: Float) throws -> Mat4F {
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_fsim_f32(theta, phi, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.
public func controlled(_ u: Mat2) throws -> Mat4 {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_controlled(&uC, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.
public func controlled(_ u: Mat2F) throws -> Mat4F {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_controlled_f32(&uC, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).
public func entanglingPowerFromWeyl(_ c: [Double]) throws -> Double {
    try needCount(c, 3, "c")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_entangling_power_from_weyl(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).
public func entanglingPowerFromWeyl(_ c: [Float]) throws -> Float {
    try needCount(c, 3, "c")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_entangling_power_from_weyl_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells how much a two-qubit gate entangles the qubits.
public func entanglingPower(_ u: Mat4) throws -> Double {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_entangling_power(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells how much a two-qubit gate entangles the qubits.
public func entanglingPower(_ u: Mat4F) throws -> Float {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_entangling_power_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.
public func locallyEquivalent(_ u: Mat4, _ v: Mat4, _ tol: Double) throws -> Bool {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var vC = makeStruct(rm_unitary_mat4(), v.data)
    var out: Int32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_locally_equivalent(&uC, &vC, tol, &out, &detail)
    try check(status, detail)
    return out != 0
}

/// Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.
public func locallyEquivalent(_ u: Mat4F, _ v: Mat4F, _ tol: Float) throws -> Bool {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var vC = makeStruct(rm_unitary_mat4_f32(), v.data)
    var out: Int32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_locally_equivalent_f32(&uC, &vC, tol, &out, &detail)
    try check(status, detail)
    return out != 0
}

/// Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates.
public func operatorSchmidtFromWeyl(_ c: [Double]) throws -> [Double] {
    try needCount(c, 3, "c")
    var out = [Double](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_schmidt_from_weyl(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates.
public func operatorSchmidtFromWeyl(_ c: [Float]) throws -> [Float] {
    try needCount(c, 3, "c")
    var out = [Float](repeating: 0, count: 4)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_schmidt_from_weyl_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the operator entanglement of a two-qubit gate from its Weyl coordinates.
public func operatorEntanglementFromWeyl(_ c: [Double]) throws -> Double {
    try needCount(c, 3, "c")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_entanglement_from_weyl(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the operator entanglement of a two-qubit gate from its Weyl coordinates.
public func operatorEntanglementFromWeyl(_ c: [Float]) throws -> Float {
    try needCount(c, 3, "c")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_entanglement_from_weyl_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the operator entanglement of a two-qubit gate.
public func operatorEntanglement(_ u: Mat4) throws -> Double {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_entanglement(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the operator entanglement of a two-qubit gate.
public func operatorEntanglement(_ u: Mat4F) throws -> Float {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_operator_entanglement_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them.
public func diamondDistanceOneQubit(_ u: Mat2, _ v: Mat2) throws -> Double {
    var uC = makeStruct(rm_unitary_mat2(), u.data)
    var vC = makeStruct(rm_unitary_mat2(), v.data)
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_diamond_distance_one_qubit(&uC, &vC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them.
public func diamondDistanceOneQubit(_ u: Mat2F, _ v: Mat2F) throws -> Float {
    var uC = makeStruct(rm_unitary_mat2_f32(), u.data)
    var vC = makeStruct(rm_unitary_mat2_f32(), v.data)
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_diamond_distance_one_qubit_f32(&uC, &vC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.
public func canonicalOverlap(_ c: [Double], _ e: [Double]) throws -> Complex {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out = rm_unitary_complex()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_overlap(c, e, &out, &detail)
    try check(status, detail)
    return Complex(raw: readNumbers(out, as: Double.self, count: 2))
}

/// Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.
public func canonicalOverlap(_ c: [Float], _ e: [Float]) throws -> ComplexF {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out = rm_unitary_complex_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_overlap_f32(c, e, &out, &detail)
    try check(status, detail)
    return ComplexF(raw: readNumbers(out, as: Float.self, count: 2))
}

/// Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.
public func canonicalProcessFidelity(_ c: [Double], _ e: [Double]) throws -> Double {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_process_fidelity(c, e, &out, &detail)
    try check(status, detail)
    return out
}

/// Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.
public func canonicalProcessFidelity(_ c: [Float], _ e: [Float]) throws -> Float {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_process_fidelity_f32(c, e, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates.
public func canonicalAverageGateInfidelity(_ c: [Double], _ e: [Double]) throws -> Double {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_average_gate_infidelity(c, e, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates.
public func canonicalAverageGateInfidelity(_ c: [Float], _ e: [Float]) throws -> Float {
    try needCount(c, 3, "c")
    try needCount(e, 3, "e")
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_canonical_average_gate_infidelity_f32(c, e, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.
public func threeCnotAngles(_ c: [Double]) throws -> [Double] {
    try needCount(c, 3, "c")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_three_cnot_angles(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.
public func threeCnotAngles(_ c: [Float]) throws -> [Float] {
    try needCount(c, 3, "c")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_three_cnot_angles_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Builds the matrix of the three-CNOT circuit from its three angles.
public func threeCnotCircuit(_ angles: [Double]) throws -> Mat4 {
    try needCount(angles, 3, "angles")
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_three_cnot_circuit(angles, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Builds the matrix of the three-CNOT circuit from its three angles.
public func threeCnotCircuit(_ angles: [Float]) throws -> Mat4F {
    try needCount(angles, 3, "angles")
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_three_cnot_circuit_f32(angles, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit.
public func synthesize(_ u: Mat4) throws -> Mat4 {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = rm_unitary_mat4()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_synthesize(&uC, &out, &detail)
    try check(status, detail)
    return Mat4(raw: readNumbers(out, as: Double.self, count: 32))
}

/// Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit.
public func synthesize(_ u: Mat4F) throws -> Mat4F {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = rm_unitary_mat4_f32()
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_synthesize_f32(&uC, &out, &detail)
    try check(status, detail)
    return Mat4F(raw: readNumbers(out, as: Float.self, count: 32))
}

/// Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).
public func mirrorWeylCoordinates(_ u: Mat4) throws -> [Double] {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_mirror_weyl_coordinates(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).
public func mirrorWeylCoordinates(_ u: Mat4F) throws -> [Float] {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_mirror_weyl_coordinates_f32(&uC, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.
public func mirrorFromWeyl(_ c: [Double]) throws -> [Double] {
    try needCount(c, 3, "c")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_mirror_from_weyl(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.
public func mirrorFromWeyl(_ c: [Float]) throws -> [Float] {
    try needCount(c, 3, "c")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_mirror_from_weyl_f32(c, &out, &detail)
    try check(status, detail)
    return out
}

/// Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.
public func cnotCountFromWeyl(_ c: [Double], _ tol: Double) throws -> Int {
    try needCount(c, 3, "c")
    var out: UInt32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cnot_count_from_weyl(c, tol, &out, &detail)
    try check(status, detail)
    return Int(out)
}

/// Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.
public func cnotCountFromWeyl(_ c: [Float], _ tol: Float) throws -> Int {
    try needCount(c, 3, "c")
    var out: UInt32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cnot_count_from_weyl_f32(c, tol, &out, &detail)
    try check(status, detail)
    return Int(out)
}

/// Tells how many CNOT gates a two-qubit gate needs (0 to 3).
public func cnotCount(_ u: Mat4, _ tol: Double) throws -> Int {
    var uC = makeStruct(rm_unitary_mat4(), u.data)
    var out: UInt32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cnot_count(&uC, tol, &out, &detail)
    try check(status, detail)
    return Int(out)
}

/// Tells how many CNOT gates a two-qubit gate needs (0 to 3).
public func cnotCount(_ u: Mat4F, _ tol: Float) throws -> Int {
    var uC = makeStruct(rm_unitary_mat4_f32(), u.data)
    var out: UInt32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_cnot_count_f32(&uC, tol, &out, &detail)
    try check(status, detail)
    return Int(out)
}

/// Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.
public func isPerfectEntangler(_ c: [Double]) throws -> Bool {
    try needCount(c, 3, "c")
    var out: Int32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_is_perfect_entangler(c, &out, &detail)
    try check(status, detail)
    return out != 0
}

/// Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.
public func isPerfectEntangler(_ c: [Float]) throws -> Bool {
    try needCount(c, 3, "c")
    var out: Int32 = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_is_perfect_entangler_f32(c, &out, &detail)
    try check(status, detail)
    return out != 0
}

/// Gives the diamond distance between a gate and the identity from the eigenphases of the gate.
public func diamondDistanceFromPhases(_ phases: [Double]) throws -> Double {
    var out: Double = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_diamond_distance_from_phases(phases, phases.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Gives the diamond distance between a gate and the identity from the eigenphases of the gate.
public func diamondDistanceFromPhases(_ phases: [Float]) throws -> Float {
    var out: Float = 0
    var detail = rm_unitary_error_detail()
    let status = rm_unitary_diamond_distance_from_phases_f32(phases, phases.count, &out, &detail)
    try check(status, detail)
    return out
}
