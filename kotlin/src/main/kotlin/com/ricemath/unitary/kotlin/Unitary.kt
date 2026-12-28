// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Change the Java source or the generator, then run the generator again.
// The functions only call the Java methods. They do no calculation.
@file:JvmName("UnitaryFunctions")

package com.ricemath.unitary.kotlin

import com.ricemath.unitary.Unitary as J

/** The error that a rejected call throws. */
typealias UnitaryException = com.ricemath.unitary.UnitaryException

/** The kind of a [UnitaryException]. */
typealias ErrorKind = com.ricemath.unitary.UnitaryException.Kind

/** The result type [Mat2] of the Java package. */
typealias Mat2 = com.ricemath.unitary.Unitary.Mat2

/** The result type [Mat4] of the Java package. */
typealias Mat4 = com.ricemath.unitary.Unitary.Mat4

/** The result type [Complex] of the Java package. */
typealias Complex = com.ricemath.unitary.Unitary.Complex

/** The result type [EulerAngles] of the Java package. */
typealias EulerAngles = com.ricemath.unitary.Unitary.EulerAngles

/** The result type [SymmetricEigen] of the Java package. */
typealias SymmetricEigen = com.ricemath.unitary.Unitary.SymmetricEigen

/** The result type [SpecialUnitary] of the Java package. */
typealias SpecialUnitary = com.ricemath.unitary.Unitary.SpecialUnitary

/** The result type [LocalFactors] of the Java package. */
typealias LocalFactors = com.ricemath.unitary.Unitary.LocalFactors

/** The result type [KakDecomposition] of the Java package. */
typealias KakDecomposition = com.ricemath.unitary.Unitary.KakDecomposition

/** The result type [Mat2F] of the Java package. */
typealias Mat2F = com.ricemath.unitary.Unitary.Mat2F

/** The result type [Mat4F] of the Java package. */
typealias Mat4F = com.ricemath.unitary.Unitary.Mat4F

/** The result type [ComplexF] of the Java package. */
typealias ComplexF = com.ricemath.unitary.Unitary.ComplexF

/** The result type [EulerAnglesF] of the Java package. */
typealias EulerAnglesF = com.ricemath.unitary.Unitary.EulerAnglesF

/** The result type [SymmetricEigenF] of the Java package. */
typealias SymmetricEigenF = com.ricemath.unitary.Unitary.SymmetricEigenF

/** The result type [SpecialUnitaryF] of the Java package. */
typealias SpecialUnitaryF = com.ricemath.unitary.Unitary.SpecialUnitaryF

/** The result type [LocalFactorsF] of the Java package. */
typealias LocalFactorsF = com.ricemath.unitary.Unitary.LocalFactorsF

/** The result type [KakDecompositionF] of the Java package. */
typealias KakDecompositionF = com.ricemath.unitary.Unitary.KakDecompositionF

/** The result type [ChamberMove] of the Java package. */
typealias ChamberMove = com.ricemath.unitary.Unitary.ChamberMove

/** The result type [ChamberReduction] of the Java package. */
typealias ChamberReduction = com.ricemath.unitary.Unitary.ChamberReduction

/** The result type [ChamberReductionF] of the Java package. */
typealias ChamberReductionF = com.ricemath.unitary.Unitary.ChamberReductionF

/**
 * Tells the version of the C library.
 */
fun version(): String = J.version()

/**
 * Builds the gate that turns one qubit about the X axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rx(theta: Double): Mat2 = J.rx(theta)

/**
 * Builds the gate that turns one qubit about the X axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rx(theta: Float): Mat2F = J.rx(theta)

/**
 * Builds the gate that turns one qubit about the Y axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun ry(theta: Double): Mat2 = J.ry(theta)

/**
 * Builds the gate that turns one qubit about the Y axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun ry(theta: Float): Mat2F = J.ry(theta)

/**
 * Builds the gate that turns one qubit about the Z axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rz(theta: Double): Mat2 = J.rz(theta)

/**
 * Builds the gate that turns one qubit about the Z axis.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rz(theta: Float): Mat2F = J.rz(theta)

/**
 * Builds the general one-qubit gate U3 from three angles.
 *
 * @param theta angle in radians
 * @param phi angle in radians
 * @param lambda angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun u3(theta: Double, phi: Double, lambda: Double): Mat2 = J.u3(theta, phi, lambda)

/**
 * Builds the general one-qubit gate U3 from three angles.
 *
 * @param theta angle in radians
 * @param phi angle in radians
 * @param lambda angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun u3(theta: Float, phi: Float, lambda: Float): Mat2F = J.u3(theta, phi, lambda)

/**
 * Builds the two-qubit gate of three canonical coordinates.
 *
 * @param a angle in radians
 * @param b angle in radians
 * @param c angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalGate(a: Double, b: Double, c: Double): Mat4 = J.canonicalGate(a, b, c)

/**
 * Builds the two-qubit gate of three canonical coordinates.
 *
 * @param a angle in radians
 * @param b angle in radians
 * @param c angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalGate(a: Float, b: Float, c: Float): Mat4F = J.canonicalGate(a, b, c)

/**
 * Builds the two-qubit gate that applies a to the first qubit and b to the second.
 *
 * @param a a 2 by 2 matrix
 * @param b a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kron(a: Mat2, b: Mat2): Mat4 = J.kron(a, b)

/**
 * Builds the two-qubit gate that applies a to the first qubit and b to the second.
 *
 * @param a a 2 by 2 matrix
 * @param b a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kron(a: Mat2F, b: Mat2F): Mat4F = J.kron(a, b)

/**
 * Finds the Z-Y-Z Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zyzAngles(u: Mat2): EulerAngles = J.zyzAngles(u)

/**
 * Finds the Z-Y-Z Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zyzAngles(u: Mat2F): EulerAnglesF = J.zyzAngles(u)

/**
 * Finds the U3 angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun u3Angles(u: Mat2): EulerAngles = J.u3Angles(u)

/**
 * Finds the U3 angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun u3Angles(u: Mat2F): EulerAnglesF = J.u3Angles(u)

/**
 * Finds the Z-X-Z Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zxzAngles(u: Mat2): EulerAngles = J.zxzAngles(u)

/**
 * Finds the Z-X-Z Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zxzAngles(u: Mat2F): EulerAnglesF = J.zxzAngles(u)

/**
 * Finds the X-Y-X Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun xyxAngles(u: Mat2): EulerAngles = J.xyxAngles(u)

/**
 * Finds the X-Y-X Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun xyxAngles(u: Mat2F): EulerAnglesF = J.xyxAngles(u)

/**
 * Finds the X-Z-X Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun xzxAngles(u: Mat2): EulerAngles = J.xzxAngles(u)

/**
 * Finds the X-Z-X Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun xzxAngles(u: Mat2F): EulerAnglesF = J.xzxAngles(u)

/**
 * Finds the Y-Z-Y Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun yzyAngles(u: Mat2): EulerAngles = J.yzyAngles(u)

/**
 * Finds the Y-Z-Y Euler angles of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun yzyAngles(u: Mat2F): EulerAnglesF = J.yzyAngles(u)

/**
 * Finds the four angles of the Z and square-root-of-X form of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zsxAngles(u: Mat2): DoubleArray = J.zsxAngles(u)

/**
 * Finds the four angles of the Z and square-root-of-X form of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun zsxAngles(u: Mat2F): FloatArray = J.zsxAngles(u)

/**
 * Finds the four angles of the phase and square-root-of-X form of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun psxAngles(u: Mat2): DoubleArray = J.psxAngles(u)

/**
 * Finds the four angles of the phase and square-root-of-X form of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun psxAngles(u: Mat2F): FloatArray = J.psxAngles(u)

/**
 * Moves a two-qubit gate into the magic basis.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun magicBasis(u: Mat4): Mat4 = J.magicBasis(u)

/**
 * Moves a two-qubit gate into the magic basis.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun magicBasis(u: Mat4F): Mat4F = J.magicBasis(u)

/**
 * Moves a two-qubit gate from the magic basis back to the standard basis.
 *
 * @param y a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun fromMagicBasis(y: Mat4): Mat4 = J.fromMagicBasis(y)

/**
 * Moves a two-qubit gate from the magic basis back to the standard basis.
 *
 * @param y a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun fromMagicBasis(y: Mat4F): Mat4F = J.fromMagicBasis(y)

/**
 * Finds the phases and real eigenvectors of a symmetric unitary 4 by 4 matrix.
 *
 * @param m a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun symmetricUnitaryEigen(m: Mat4): SymmetricEigen = J.symmetricUnitaryEigen(m)

/**
 * Finds the phases and real eigenvectors of a symmetric unitary 4 by 4 matrix.
 *
 * @param m a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun symmetricUnitaryEigen(m: Mat4F): SymmetricEigenF = J.symmetricUnitaryEigen(m)

/**
 * Reduces four phases into the Weyl chamber.
 *
 * @param phases four numbers
 * @throws UnitaryException when the library rejects the input
 */
fun weylChamber(phases: DoubleArray): ChamberReduction = J.weylChamber(phases)

/**
 * Reduces four phases into the Weyl chamber.
 *
 * @param phases four numbers
 * @throws UnitaryException when the library rejects the input
 */
fun weylChamber(phases: FloatArray): ChamberReductionF = J.weylChamber(phases)

/**
 * Finds the three Weyl coordinates of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun weylCoordinates(u: Mat4): DoubleArray = J.weylCoordinates(u)

/**
 * Finds the three Weyl coordinates of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun weylCoordinates(u: Mat4F): FloatArray = J.weylCoordinates(u)

/**
 * Finds the three Makhlin invariants (real and imaginary part of G1, then G2).
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun makhlinInvariants(u: Mat4): DoubleArray = J.makhlinInvariants(u)

/**
 * Finds the three Makhlin invariants (real and imaginary part of G1, then G2).
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun makhlinInvariants(u: Mat4F): FloatArray = J.makhlinInvariants(u)

/**
 * Finds the Makhlin invariants from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun makhlinFromWeyl(c: DoubleArray): DoubleArray = J.makhlinFromWeyl(c)

/**
 * Finds the Makhlin invariants from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun makhlinFromWeyl(c: FloatArray): FloatArray = J.makhlinFromWeyl(c)

/**
 * Splits a two-qubit gate into local gates and canonical coordinates (KAK).
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kakDecompose(u: Mat4): KakDecomposition = J.kakDecompose(u)

/**
 * Splits a two-qubit gate into local gates and canonical coordinates (KAK).
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kakDecompose(u: Mat4F): KakDecompositionF = J.kakDecompose(u)

/**
 * Splits a two-qubit gate that is a product of two one-qubit gates into its factors.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kronFactor(u: Mat4): LocalFactors = J.kronFactor(u)

/**
 * Splits a two-qubit gate that is a product of two one-qubit gates into its factors.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun kronFactor(u: Mat4F): LocalFactorsF = J.kronFactor(u)

/**
 * Measures how far a d by d matrix is from unitary.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun unitarityDefect(d: Int, u: DoubleArray): Double = J.unitarityDefect(d, u)

/**
 * Measures how far a d by d matrix is from unitary.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun unitarityDefect(d: Int, u: FloatArray): Float = J.unitarityDefect(d, u)

/**
 * Finds the trace overlap of two d by d matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun traceOverlap(d: Int, u: DoubleArray, v: DoubleArray): Complex = J.traceOverlap(d, u, v)

/**
 * Finds the trace overlap of two d by d matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun traceOverlap(d: Int, u: FloatArray, v: FloatArray): ComplexF = J.traceOverlap(d, u, v)

/**
 * Finds the process fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun processFidelity(d: Int, u: DoubleArray, v: DoubleArray): Double = J.processFidelity(d, u, v)

/**
 * Finds the process fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun processFidelity(d: Int, u: FloatArray, v: FloatArray): Float = J.processFidelity(d, u, v)

/**
 * Finds the average gate fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun averageGateFidelity(d: Int, u: DoubleArray, v: DoubleArray): Double = J.averageGateFidelity(d, u, v)

/**
 * Finds the average gate fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun averageGateFidelity(d: Int, u: FloatArray, v: FloatArray): Float = J.averageGateFidelity(d, u, v)

/**
 * Finds one minus the average gate fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun averageGateInfidelity(d: Int, u: DoubleArray, v: DoubleArray): Double = J.averageGateInfidelity(d, u, v)

/**
 * Finds one minus the average gate fidelity of two d by d unitary matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun averageGateInfidelity(d: Int, u: FloatArray, v: FloatArray): Float = J.averageGateInfidelity(d, u, v)

/**
 * Finds the Frobenius distance of two d by d matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun frobeniusDistance(d: Int, u: DoubleArray, v: DoubleArray): Double = J.frobeniusDistance(d, u, v)

/**
 * Finds the Frobenius distance of two d by d matrices.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun frobeniusDistance(d: Int, u: FloatArray, v: FloatArray): Float = J.frobeniusDistance(d, u, v)

/**
 * Finds the distance of two d by d matrices when a global phase is ignored.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun phaseInvariantDistance(d: Int, u: DoubleArray, v: DoubleArray): Double = J.phaseInvariantDistance(d, u, v)

/**
 * Finds the distance of two d by d matrices when a global phase is ignored.
 *
 * @param d the dimension, 1 to 16
 * @param u the matrix as d*d complex numbers, row by row, as re, im pairs
 * @param v the matrix as d*d complex numbers, row by row, as re, im pairs
 * @throws UnitaryException when the library rejects the input
 */
fun phaseInvariantDistance(d: Int, u: FloatArray, v: FloatArray): Float = J.phaseInvariantDistance(d, u, v)

/**
 * Splits a two-qubit gate into a gate of determinant one and a global phase.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun specialUnitary(u: Mat4): SpecialUnitary = J.specialUnitary(u)

/**
 * Splits a two-qubit gate into a gate of determinant one and a global phase.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun specialUnitary(u: Mat4F): SpecialUnitaryF = J.specialUnitary(u)

/**
 * Builds the two-qubit gate that turns about X on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rxx(theta: Double): Mat4 = J.rxx(theta)

/**
 * Builds the two-qubit gate that turns about X on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rxx(theta: Float): Mat4F = J.rxx(theta)

/**
 * Builds the two-qubit gate that turns about Y on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun ryy(theta: Double): Mat4 = J.ryy(theta)

/**
 * Builds the two-qubit gate that turns about Y on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun ryy(theta: Float): Mat4F = J.ryy(theta)

/**
 * Builds the two-qubit gate that turns about Z on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rzz(theta: Double): Mat4 = J.rzz(theta)

/**
 * Builds the two-qubit gate that turns about Z on both qubits.
 *
 * @param theta angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun rzz(theta: Float): Mat4F = J.rzz(theta)

/**
 * Builds the controlled-phase gate.
 *
 * @param phi angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun cphase(phi: Double): Mat4 = J.cphase(phi)

/**
 * Builds the controlled-phase gate.
 *
 * @param phi angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun cphase(phi: Float): Mat4F = J.cphase(phi)

/**
 * Builds the fSim gate.
 *
 * @param theta angle in radians
 * @param phi angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun fsim(theta: Double, phi: Double): Mat4 = J.fsim(theta, phi)

/**
 * Builds the fSim gate.
 *
 * @param theta angle in radians
 * @param phi angle in radians
 * @throws UnitaryException when the library rejects the input
 */
fun fsim(theta: Float, phi: Float): Mat4F = J.fsim(theta, phi)

/**
 * Builds the controlled version of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun controlled(u: Mat2): Mat4 = J.controlled(u)

/**
 * Builds the controlled version of a one-qubit gate.
 *
 * @param u a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun controlled(u: Mat2F): Mat4F = J.controlled(u)

/**
 * Finds the entangling power from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun entanglingPowerFromWeyl(c: DoubleArray): Double = J.entanglingPowerFromWeyl(c)

/**
 * Finds the entangling power from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun entanglingPowerFromWeyl(c: FloatArray): Float = J.entanglingPowerFromWeyl(c)

/**
 * Finds the entangling power of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun entanglingPower(u: Mat4): Double = J.entanglingPower(u)

/**
 * Finds the entangling power of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun entanglingPower(u: Mat4F): Float = J.entanglingPower(u)

/**
 * Tells whether two two-qubit gates differ only by one-qubit gates.
 *
 * @param u a 4 by 4 matrix
 * @param v a 4 by 4 matrix
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun locallyEquivalent(u: Mat4, v: Mat4, tol: Double = 1e-9): Boolean = J.locallyEquivalent(u, v, tol)

/**
 * Tells whether two two-qubit gates differ only by one-qubit gates.
 *
 * @param u a 4 by 4 matrix
 * @param v a 4 by 4 matrix
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun locallyEquivalent(u: Mat4F, v: Mat4F, tol: Float = 1e-6f): Boolean = J.locallyEquivalent(u, v, tol)

/**
 * Finds the four operator Schmidt coefficients from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun operatorSchmidtFromWeyl(c: DoubleArray): DoubleArray = J.operatorSchmidtFromWeyl(c)

/**
 * Finds the four operator Schmidt coefficients from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun operatorSchmidtFromWeyl(c: FloatArray): FloatArray = J.operatorSchmidtFromWeyl(c)

/**
 * Finds the operator entanglement from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun operatorEntanglementFromWeyl(c: DoubleArray): Double = J.operatorEntanglementFromWeyl(c)

/**
 * Finds the operator entanglement from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun operatorEntanglementFromWeyl(c: FloatArray): Float = J.operatorEntanglementFromWeyl(c)

/**
 * Finds the operator entanglement of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun operatorEntanglement(u: Mat4): Double = J.operatorEntanglement(u)

/**
 * Finds the operator entanglement of a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun operatorEntanglement(u: Mat4F): Float = J.operatorEntanglement(u)

/**
 * Finds the diamond distance of two one-qubit gates.
 *
 * @param u a 2 by 2 matrix
 * @param v a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun diamondDistanceOneQubit(u: Mat2, v: Mat2): Double = J.diamondDistanceOneQubit(u, v)

/**
 * Finds the diamond distance of two one-qubit gates.
 *
 * @param u a 2 by 2 matrix
 * @param v a 2 by 2 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun diamondDistanceOneQubit(u: Mat2F, v: Mat2F): Float = J.diamondDistanceOneQubit(u, v)

/**
 * Finds the overlap of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalOverlap(c: DoubleArray, e: DoubleArray): Complex = J.canonicalOverlap(c, e)

/**
 * Finds the overlap of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalOverlap(c: FloatArray, e: FloatArray): ComplexF = J.canonicalOverlap(c, e)

/**
 * Finds the process fidelity of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalProcessFidelity(c: DoubleArray, e: DoubleArray): Double = J.canonicalProcessFidelity(c, e)

/**
 * Finds the process fidelity of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalProcessFidelity(c: FloatArray, e: FloatArray): Float = J.canonicalProcessFidelity(c, e)

/**
 * Finds the average gate infidelity of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalAverageGateInfidelity(c: DoubleArray, e: DoubleArray): Double = J.canonicalAverageGateInfidelity(c, e)

/**
 * Finds the average gate infidelity of two canonical gates.
 *
 * @param c three numbers
 * @param e three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun canonicalAverageGateInfidelity(c: FloatArray, e: FloatArray): Float = J.canonicalAverageGateInfidelity(c, e)

/**
 * Finds the three angles of the three-CNOT circuit of a gate.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun threeCnotAngles(c: DoubleArray): DoubleArray = J.threeCnotAngles(c)

/**
 * Finds the three angles of the three-CNOT circuit of a gate.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun threeCnotAngles(c: FloatArray): FloatArray = J.threeCnotAngles(c)

/**
 * Builds the gate of the three-CNOT circuit from its angles.
 *
 * @param angles three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun threeCnotCircuit(angles: DoubleArray): Mat4 = J.threeCnotCircuit(angles)

/**
 * Builds the gate of the three-CNOT circuit from its angles.
 *
 * @param angles three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun threeCnotCircuit(angles: FloatArray): Mat4F = J.threeCnotCircuit(angles)

/**
 * Rebuilds a two-qubit gate from its KAK parts.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun synthesize(u: Mat4): Mat4 = J.synthesize(u)

/**
 * Rebuilds a two-qubit gate from its KAK parts.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun synthesize(u: Mat4F): Mat4F = J.synthesize(u)

/**
 * Finds the Weyl coordinates of a gate followed by SWAP.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun mirrorWeylCoordinates(u: Mat4): DoubleArray = J.mirrorWeylCoordinates(u)

/**
 * Finds the Weyl coordinates of a gate followed by SWAP.
 *
 * @param u a 4 by 4 matrix
 * @throws UnitaryException when the library rejects the input
 */
fun mirrorWeylCoordinates(u: Mat4F): FloatArray = J.mirrorWeylCoordinates(u)

/**
 * Finds the mirror Weyl coordinates from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun mirrorFromWeyl(c: DoubleArray): DoubleArray = J.mirrorFromWeyl(c)

/**
 * Finds the mirror Weyl coordinates from Weyl coordinates.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun mirrorFromWeyl(c: FloatArray): FloatArray = J.mirrorFromWeyl(c)

/**
 * Finds the least number of CNOT gates from Weyl coordinates.
 *
 * @param c three numbers
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun cnotCountFromWeyl(c: DoubleArray, tol: Double = 1e-9): Int = J.cnotCountFromWeyl(c, tol)

/**
 * Finds the least number of CNOT gates from Weyl coordinates.
 *
 * @param c three numbers
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun cnotCountFromWeyl(c: FloatArray, tol: Float = 1e-6f): Int = J.cnotCountFromWeyl(c, tol)

/**
 * Finds the least number of CNOT gates for a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun cnotCount(u: Mat4, tol: Double = 1e-9): Int = J.cnotCount(u, tol)

/**
 * Finds the least number of CNOT gates for a two-qubit gate.
 *
 * @param u a 4 by 4 matrix
 * @param tol the tolerance, at least 0
 * @throws UnitaryException when the library rejects the input
 */
fun cnotCount(u: Mat4F, tol: Float = 1e-6f): Int = J.cnotCount(u, tol)

/**
 * Tells whether Weyl coordinates belong to a perfect entangler.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun isPerfectEntangler(c: DoubleArray): Boolean = J.isPerfectEntangler(c)

/**
 * Tells whether Weyl coordinates belong to a perfect entangler.
 *
 * @param c three numbers
 * @throws UnitaryException when the library rejects the input
 */
fun isPerfectEntangler(c: FloatArray): Boolean = J.isPerfectEntangler(c)

/**
 * Finds the diamond distance from the phases of an eigenvalue list.
 *
 * @param phases the phases in radians
 * @throws UnitaryException when the library rejects the input
 */
fun diamondDistanceFromPhases(phases: DoubleArray): Double = J.diamondDistanceFromPhases(phases)

/**
 * Finds the diamond distance from the phases of an eigenvalue list.
 *
 * @param phases the phases in radians
 * @throws UnitaryException when the library rejects the input
 */
fun diamondDistanceFromPhases(phases: FloatArray): Float = J.diamondDistanceFromPhases(phases)
