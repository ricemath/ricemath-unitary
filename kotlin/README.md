# ricemath-unitary for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-unitary/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-unitary/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-unitary/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-unitary/blob/main/vb/README.md)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
This package does that work for gates on one quantum bit (a qubit) and on two qubits.
It is a thin layer over the Java package. It uses named arguments, default values and results with field names.
It does no calculation of its own. It gives each function in `Double` and in `Float`.

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/kotlin).

## Install

The package is for the desktop and server JVM, with Java 22 or later. It does not run on Android.
You need the native library `libricemath_unitary_capi` (the file name is `ricemath_unitary_capi.dll` on Windows and `libricemath_unitary_capi.dylib` on macOS).
Install with Maven dependency `com.ricemath:ricemath-unitary:0.1.2` and Gradle `implementation("com.ricemath:ricemath-unitary:0.1.2")`. If this version is unavailable, build it from the source folder with `javac` and `kotlinc`:

1. Build the native library once: `cargo build --release -p ricemath-unitary-capi`.
2. Compile the Java classes: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin layer and your program: `kotlinc -jvm-target 22 -cp classes -d out $(find kotlin/src/main -name '*.kt') YourProgram.kt`.
4. Run it: `java --enable-native-access=ALL-UNNAMED -Dricemath.unitary.lib=/path/to/libricemath_unitary_capi.so -cp classes:out:/path/to/kotlin-stdlib.jar YourProgramKt`.

The Java package looks for the native file in this order: the system property `ricemath.unitary.lib`, the environment variable `RICEMATH_UNITARY_LIB`, a library packed in the jar, the system library path.

## Example

The example builds a CNOT-like gate, finds its Weyl coordinates, counts the CNOT gates it needs, checks a one-qubit gate and then shows an error.

```kotlin
import com.ricemath.unitary.kotlin.UnitaryException
import com.ricemath.unitary.kotlin.canonicalGate
import com.ricemath.unitary.kotlin.cnotCount
import com.ricemath.unitary.kotlin.rx
import com.ricemath.unitary.kotlin.unitarityDefect
import com.ricemath.unitary.kotlin.weylCoordinates

/** The example of kotlin/README.md. The gate compares its output with the page. */
fun main() {
    val gate = canonicalGate(a = Math.PI / 4, b = 0.0, c = 0.0)
    val weyl = weylCoordinates(gate)
    println("Weyl coordinates: " + weyl.joinToString(" ") { "%.6f".format(it + 0.0) })
    println("CNOT gates needed: " + cnotCount(gate))
    val u = rx(Math.PI / 2).data()
    println("Defect of rx(pi/2): " + "%.6f".format(unitarityDefect(d = 2, u = u)))
    try {
        rx(Double.NaN)
    } catch (e: UnitaryException) {
        println("Error kind: " + e.kind())
        println("Field: " + e.field())
        println("Reason: " + e.reason())
    }
}
```

<!-- expected output of kotlin/examples/Example.kt -->

```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT gates needed: 1
Defect of rx(pi/2): 0.000000
Error kind: INVALID_INPUT
Field: theta
Reason: must be finite
```

## Errors

A call that the library rejects throws `UnitaryException`. It is an unchecked exception. The process does not stop.
You read the parts of the error: `kind()` (`ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`), `argumentIndex()` (the place of the bad argument, from 0, or -1), `field()`, `reason()`, and `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` when the library sets them.
A wrong array length in a `Mat2` or a `Mat4` throws `IllegalArgumentException` before the call.

```kotlin
try {
    rx(Double.NaN)
} catch (e: UnitaryException) {
    println("${e.kind()} ${e.field()} ${e.reason()}")
}
```

```text
INVALID_INPUT theta must be finite
```

## Results

- Angles and phases are in radians.
- A matrix is a `Mat2` (2 by 2) or a `Mat4` (4 by 4). `data()` has the real and imaginary part of every entry, row by row. The `Float` forms are `Mat2F` and `Mat4F`.
- A result with several parts is a record with field names, for example `EulerAngles` with `theta`, `phi`, `lambda` and `phase`.
- No function of this library gives a standard deviation or an uncertainty note, so there is nothing of that kind to read.

## Functions

Each line is one function. The `Double` form and the `Float` form share the line: the `Float` form takes `Float` inputs and `FloatArray` inputs and gives the `F` forms of the results. `tol` has a default value (1e-9 for `Double`, 1e-6 for `Float`). The library has no `bulk` call and no `batch` call.

<!-- functions-table: begin, written by tools/gen_kotlin.py -->

| Function | Inputs, with units | Result, with unit | What it does |
| --- | --- | --- | --- |
| `version` | none | `String` | Tells the version of the C library. |
| `rx` | `theta: Double` (angle in radians) | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the X axis. |
| `ry` | `theta: Double` (angle in radians) | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the Y axis. |
| `rz` | `theta: Double` (angle in radians) | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the Z axis. |
| `u3` | `theta: Double` (angle in radians), `phi: Double` (angle in radians), `lambda: Double` (angle in radians) | `Mat2`, a 2 by 2 matrix | Builds the general one-qubit gate U3 from three angles. |
| `canonicalGate` | `a: Double` (angle in radians), `b: Double` (angle in radians), `c: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate of three canonical coordinates. |
| `kron` | `a: Mat2` (a 2 by 2 matrix), `b: Mat2` (a 2 by 2 matrix) | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that applies a to the first qubit and b to the second. |
| `zyzAngles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the Z-Y-Z Euler angles of a one-qubit gate. |
| `u3Angles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the U3 angles of a one-qubit gate. |
| `zxzAngles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the Z-X-Z Euler angles of a one-qubit gate. |
| `xyxAngles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the X-Y-X Euler angles of a one-qubit gate. |
| `xzxAngles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the X-Z-X Euler angles of a one-qubit gate. |
| `yzyAngles` | `u: Mat2` (a 2 by 2 matrix) | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians) | Finds the Y-Z-Y Euler angles of a one-qubit gate. |
| `zsxAngles` | `u: Mat2` (a 2 by 2 matrix) | a `DoubleArray` in radians | Finds the four angles of the Z and square-root-of-X form of a one-qubit gate. |
| `psxAngles` | `u: Mat2` (a 2 by 2 matrix) | a `DoubleArray` in radians | Finds the four angles of the phase and square-root-of-X form of a one-qubit gate. |
| `magicBasis` | `u: Mat4` (a 4 by 4 matrix) | `Mat4`, a 4 by 4 matrix | Moves a two-qubit gate into the magic basis. |
| `fromMagicBasis` | `y: Mat4` (a 4 by 4 matrix) | `Mat4`, a 4 by 4 matrix | Moves a two-qubit gate from the magic basis back to the standard basis. |
| `symmetricUnitaryEigen` | `m: Mat4` (a 4 by 4 matrix) | `SymmetricEigen` with `phases` (radians) and `o` | Finds the phases and real eigenvectors of a symmetric unitary 4 by 4 matrix. |
| `weylChamber` | `phases: DoubleArray` (four numbers) | `ChamberReduction` with `theta`, `raw`, `c` (radians) and `moves` | Reduces four phases into the Weyl chamber. |
| `weylCoordinates` | `u: Mat4` (a 4 by 4 matrix) | a `DoubleArray` in radians | Finds the three Weyl coordinates of a two-qubit gate. |
| `makhlinInvariants` | `u: Mat4` (a 4 by 4 matrix) | a `DoubleArray` | Finds the three Makhlin invariants (real and imaginary part of G1, then G2). |
| `makhlinFromWeyl` | `c: DoubleArray` (three numbers) | a `DoubleArray` in radians | Finds the Makhlin invariants from Weyl coordinates. |
| `kakDecompose` | `u: Mat4` (a 4 by 4 matrix) | `KakDecomposition` with `phase` (radians), `a0`, `a1`, `c`, `b0`, `b1` | Splits a two-qubit gate into local gates and canonical coordinates (KAK). |
| `kronFactor` | `u: Mat4` (a 4 by 4 matrix) | `LocalFactors` with `phase` (radians), `a` and `b` | Splits a two-qubit gate that is a product of two one-qubit gates into its factors. |
| `unitarityDefect` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Measures how far a d by d matrix is from unitary. |
| `traceOverlap` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | `Complex` with `re` and `im` | Finds the trace overlap of two d by d matrices. |
| `processFidelity` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Finds the process fidelity of two d by d unitary matrices. |
| `averageGateFidelity` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Finds the average gate fidelity of two d by d unitary matrices. |
| `averageGateInfidelity` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Finds one minus the average gate fidelity of two d by d unitary matrices. |
| `frobeniusDistance` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Finds the Frobenius distance of two d by d matrices. |
| `phaseInvariantDistance` | `d: Int` (the dimension, 1 to 16), `u: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs), `v: DoubleArray` (the matrix as d*d complex numbers, row by row, as re, im pairs) | a `Double`, no unit | Finds the distance of two d by d matrices when a global phase is ignored. |
| `specialUnitary` | `u: Mat4` (a 4 by 4 matrix) | `SpecialUnitary` with `x` and `g` (radians) | Splits a two-qubit gate into a gate of determinant one and a global phase. |
| `rxx` | `theta: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about X on both qubits. |
| `ryy` | `theta: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Y on both qubits. |
| `rzz` | `theta: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Z on both qubits. |
| `cphase` | `phi: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the controlled-phase gate. |
| `fsim` | `theta: Double` (angle in radians), `phi: Double` (angle in radians) | `Mat4`, a 4 by 4 matrix | Builds the fSim gate. |
| `controlled` | `u: Mat2` (a 2 by 2 matrix) | `Mat4`, a 4 by 4 matrix | Builds the controlled version of a one-qubit gate. |
| `entanglingPowerFromWeyl` | `c: DoubleArray` (three numbers) | a `Double`, no unit | Finds the entangling power from Weyl coordinates. |
| `entanglingPower` | `u: Mat4` (a 4 by 4 matrix) | a `Double`, no unit | Finds the entangling power of a two-qubit gate. |
| `locallyEquivalent` | `u: Mat4` (a 4 by 4 matrix), `v: Mat4` (a 4 by 4 matrix), `tol: Double` (the tolerance, at least 0) | a `Boolean` | Tells whether two two-qubit gates differ only by one-qubit gates. |
| `operatorSchmidtFromWeyl` | `c: DoubleArray` (three numbers) | a `DoubleArray` in radians | Finds the four operator Schmidt coefficients from Weyl coordinates. |
| `operatorEntanglementFromWeyl` | `c: DoubleArray` (three numbers) | a `Double`, no unit | Finds the operator entanglement from Weyl coordinates. |
| `operatorEntanglement` | `u: Mat4` (a 4 by 4 matrix) | a `Double`, no unit | Finds the operator entanglement of a two-qubit gate. |
| `diamondDistanceOneQubit` | `u: Mat2` (a 2 by 2 matrix), `v: Mat2` (a 2 by 2 matrix) | a `Double`, no unit | Finds the diamond distance of two one-qubit gates. |
| `canonicalOverlap` | `c: DoubleArray` (three numbers), `e: DoubleArray` (three numbers) | `Complex` with `re` and `im` | Finds the overlap of two canonical gates. |
| `canonicalProcessFidelity` | `c: DoubleArray` (three numbers), `e: DoubleArray` (three numbers) | a `Double`, no unit | Finds the process fidelity of two canonical gates. |
| `canonicalAverageGateInfidelity` | `c: DoubleArray` (three numbers), `e: DoubleArray` (three numbers) | a `Double`, no unit | Finds the average gate infidelity of two canonical gates. |
| `threeCnotAngles` | `c: DoubleArray` (three numbers) | a `DoubleArray` in radians | Finds the three angles of the three-CNOT circuit of a gate. |
| `threeCnotCircuit` | `angles: DoubleArray` (three numbers) | `Mat4`, a 4 by 4 matrix | Builds the gate of the three-CNOT circuit from its angles. |
| `synthesize` | `u: Mat4` (a 4 by 4 matrix) | `Mat4`, a 4 by 4 matrix | Rebuilds a two-qubit gate from its KAK parts. |
| `mirrorWeylCoordinates` | `u: Mat4` (a 4 by 4 matrix) | a `DoubleArray` in radians | Finds the Weyl coordinates of a gate followed by SWAP. |
| `mirrorFromWeyl` | `c: DoubleArray` (three numbers) | a `DoubleArray` in radians | Finds the mirror Weyl coordinates from Weyl coordinates. |
| `cnotCountFromWeyl` | `c: DoubleArray` (three numbers), `tol: Double` (the tolerance, at least 0) | an `Int`, a count | Finds the least number of CNOT gates from Weyl coordinates. |
| `cnotCount` | `u: Mat4` (a 4 by 4 matrix), `tol: Double` (the tolerance, at least 0) | an `Int`, a count | Finds the least number of CNOT gates for a two-qubit gate. |
| `isPerfectEntangler` | `c: DoubleArray` (three numbers) | a `Boolean` | Tells whether Weyl coordinates belong to a perfect entangler. |
| `diamondDistanceFromPhases` | `phases: DoubleArray` (the phases in radians) | a `Double`, no unit | Finds the diamond distance from the phases of an eigenvalue list. |

<!-- functions-table: end -->

### `rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

The table above has the inputs and the result of `rx`. Both the `Double` form and the `Float` form have this name.

### `ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

The table above has the inputs and the result of `ry`. Both the `Double` form and the `Float` form have this name.

### `rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

The table above has the inputs and the result of `rz`. Both the `Double` form and the `Float` form have this name.

### `u3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

The table above has the inputs and the result of `u3`. Both the `Double` form and the `Float` form have this name.

### `canonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

The table above has the inputs and the result of `canonicalGate`. Both the `Double` form and the `Float` form have this name.

### `kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

The table above has the inputs and the result of `kron`. Both the `Double` form and the `Float` form have this name.

### `zyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

The table above has the inputs and the result of `zyzAngles`. Both the `Double` form and the `Float` form have this name.

### `u3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

The table above has the inputs and the result of `u3Angles`. Both the `Double` form and the `Float` form have this name.

### `zxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

The table above has the inputs and the result of `zxzAngles`. Both the `Double` form and the `Float` form have this name.

### `magicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

The table above has the inputs and the result of `magicBasis`. Both the `Double` form and the `Float` form have this name.

### `fromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

The table above has the inputs and the result of `fromMagicBasis`. Both the `Double` form and the `Float` form have this name.

### `symmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

The table above has the inputs and the result of `symmetricUnitaryEigen`. Both the `Double` form and the `Float` form have this name.

### `weylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

The table above has the inputs and the result of `weylChamber`. Both the `Double` form and the `Float` form have this name.

### `weylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

The table above has the inputs and the result of `weylCoordinates`. Both the `Double` form and the `Float` form have this name.

### `makhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

The table above has the inputs and the result of `makhlinInvariants`. Both the `Double` form and the `Float` form have this name.

### `makhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

The table above has the inputs and the result of `makhlinFromWeyl`. Both the `Double` form and the `Float` form have this name.

### `kakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

The table above has the inputs and the result of `kakDecompose`. Both the `Double` form and the `Float` form have this name.

### `kronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

The table above has the inputs and the result of `kronFactor`. Both the `Double` form and the `Float` form have this name.

### `unitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

The table above has the inputs and the result of `unitarityDefect`. Both the `Double` form and the `Float` form have this name.

### `traceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

The table above has the inputs and the result of `traceOverlap`. Both the `Double` form and the `Float` form have this name.

### `processFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

The table above has the inputs and the result of `processFidelity`. Both the `Double` form and the `Float` form have this name.

### `averageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

The table above has the inputs and the result of `averageGateFidelity`. Both the `Double` form and the `Float` form have this name.

### `averageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

The table above has the inputs and the result of `averageGateInfidelity`. Both the `Double` form and the `Float` form have this name.

### `frobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

The table above has the inputs and the result of `frobeniusDistance`. Both the `Double` form and the `Float` form have this name.

### `phaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

The table above has the inputs and the result of `phaseInvariantDistance`. Both the `Double` form and the `Float` form have this name.

### `specialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

The table above has the inputs and the result of `specialUnitary`. Both the `Double` form and the `Float` form have this name.

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. The batch functions and the kernel switches exist in the Rust crate only; the C library does not export them.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **Unreleased:** the first Kotlin package. It is a layer over the Java package with every function that the Java package has, in `Double` and `Float`. Install with Maven dependency `com.ricemath:ricemath-unitary:0.1.2` and Gradle `implementation("com.ricemath:ricemath-unitary:0.1.2")`. If unavailable, build it from the source using the steps in Install above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
