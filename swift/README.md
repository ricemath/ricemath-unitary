# ricemath-unitary for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-unitary/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-unitary/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-unitary/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-unitary/blob/main/vb/README.md)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
This package does that work for gates on one quantum bit (a qubit) and on two qubits.
It gives each function in `Double` and in `Float`.
It calls the native C library of ricemath-unitary. It uses no other package.

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/swift).

## Install

You need Swift 6 on Linux and the Rust tool `cargo`. The parts for iPhone and Mac are not in this release.
The package is not on a Swift package index yet. Use it from the source:

1. Build the native library once: `cargo build --release -p ricemath-unitary-capi`. This makes `target/release/libricemath_unitary_capi.so`.
2. Add the `swift/` folder of this repository as a path dependency in the `Package.swift` of your program:

   ```swift
   dependencies: [.package(path: "../ricemath-unitary/swift")],
   targets: [.executableTarget(name: "MyProgram", dependencies: [
       .product(name: "RiceMathUnitary", package: "swift")])]
   ```

3. Tell the linker where the native library is, and where the loader finds it when the program runs:
   `swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release`.

The package has no `unsafeFlags` and no other dependency.

## Example

The example builds a CNOT-like gate, finds its Weyl coordinates, counts the CNOT gates it needs, checks a one-qubit gate and then shows an error.

<!-- example source of swift/Sources/RiceMathUnitaryExample/main.swift -->

```swift
import Foundation
import RiceMathUnitary

func show(_ x: Double) -> String {
    String(format: "%.6f", x + 0.0)
}

do {
    let gate = try canonicalGate(Double.pi / 4, 0.0, 0.0)
    let weyl = try weylCoordinates(gate)
    print("Weyl coordinates: \(show(weyl[0])) \(show(weyl[1])) \(show(weyl[2]))")
    print("CNOT gates needed: \(try cnotCount(gate, 1e-9))")
    let defect = try unitarityDefect(2, try rx(Double.pi / 2).data)
    print("Defect of rx(pi/2): \(show(defect))")
    _ = try rx(Double.nan)
} catch let error as UnitaryError {
    print("Error kind: \(error.kind)")
    print("Field: \(error.field)")
    print("Reason: \(error.reason)")
}
```

<!-- expected output of swift/Sources/RiceMathUnitaryExample/main.swift -->

```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT gates needed: 1
Defect of rx(pi/2): 0.000000
Error kind: invalidInput
Field: theta
Reason: must be finite
```

## Numbers and matrices

- Angles and phases are in radians.
- A matrix is a `Mat2` (2 by 2) or a `Mat4` (4 by 4). Each holds `data`, the real and imaginary part of every entry, row by row. `re(row, column)` and `im(row, column)` read one entry. The two-qubit basis order is `2 q0 + q1`.
- A function with the argument `d` takes a flat row-by-row array of `d * d` complex numbers (`2 * d * d` numbers), with `1 <= d <= 16`.
- A `Float` call takes `Float` arguments and gives `Mat2F`, `Mat4F` and the other types that end in `F`, or `[Float]`.
- Results are structs. They are `Sendable`, so you may pass them between threads.
- The library has no function with a standard deviation (an uncertain result), so no result has a note about one.

## Errors

A call that the library rejects throws `UnitaryError`. The program does not stop.
The status number of the library never reaches you. You read the parts instead:

- `kind`: the enum `UnitaryErrorKind`: `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`.
- `argumentIndex`: the zero-based place of the bad argument, or -1.
- `field`: the name of the bad field. `reason`: a short text.
- `expected`, `found` and `index`: counts, when the library sets them (`nil` if not).
- `expectedValue` and `foundValue`: numbers, when the library sets them (`nil` if not).

A wrong number of values in a `Mat2`, a `Mat4` or a list of fixed length throws `invalidInput` before the call.

```swift
do {
    _ = try rx(Double.nan)
} catch let error as UnitaryError {
    print(error.kind, error.field, error.reason)
}
```

```text
invalidInput theta must be finite
```

## Threads and memory

The library keeps no state. You may call any function from many threads at once.
Each call makes its own copies of the data, and no memory stays after the call.

## Functions

<!-- functions: begin (written by tools/gen_swift.py, do not edit) -->

Each function is a free function of the module `RiceMathUnitary` in lowerCamelCase. Each one has a `Double` form and a `Float` form, and each one throws `UnitaryError`. The `Float` form shares the line of the `Double` form.

| Function | Inputs (unit) | Result (unit) | What it does |
| --- | --- | --- | --- |
| `rx` | `theta: Double` (radian) | `Mat2` (no unit) | Builds the gate that turns one qubit about the X axis by an angle that you give. |
| `ry` | `theta: Double` (radian) | `Mat2` (no unit) | Builds the gate that turns one qubit about the Y axis by an angle that you give. |
| `rz` | `theta: Double` (radian) | `Mat2` (no unit) | Builds the gate that turns one qubit about the Z axis by an angle that you give. |
| `u3` | `theta: Double` (radian), `phi: Double` (radian), `lambda: Double` (radian) | `Mat2` (no unit) | Builds any one-qubit gate from three angles. |
| `canonicalGate` | `a: Double` (radian), `b: Double` (radian), `c: Double` (radian) | `Mat4` (no unit) | Builds the core part of a two-qubit gate from three numbers. |
| `kron` | `a: Mat2` (no unit), `b: Mat2` (no unit) | `Mat4` (no unit) | Puts two one-qubit gates side by side and gives one two-qubit gate. |
| `zyzAngles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. |
| `u3Angles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Gives the three angles that you need for the `u3` gate to make the same gate. |
| `zxzAngles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. |
| `magicBasis` | `u: Mat4` (no unit) | `Mat4` (no unit) | Writes a two-qubit gate in the magic basis. |
| `fromMagicBasis` | `y: Mat4` (no unit) | `Mat4` (no unit) | Takes a gate that is written in the magic basis and gives it back in the usual basis. |
| `symmetricUnitaryEigen` | `m: Mat4` (no unit) | `SymmetricEigen` (no unit) | Finds the hidden phases of a symmetric two-qubit matrix. |
| `weylChamber` | `phases: [Double]` (radian) | `ChamberReduction` (radian) | Moves four phases into the Weyl chamber and gives the three coordinates of the gate. |
| `weylCoordinates` | `u: Mat4` (no unit) | `[Double]` (radian) | Tells where a two-qubit gate is in the Weyl chamber. |
| `makhlinInvariants` | `u: Mat4` (no unit) | `[Double]` (no unit) | Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. |
| `makhlinFromWeyl` | `c: [Double]` (radian) | `[Double]` (no unit) | Turns the three Weyl coordinates of a gate into its three Makhlin numbers. |
| `kakDecompose` | `u: Mat4` (no unit) | `KakDecomposition` (no unit) | Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. |
| `kronFactor` | `u: Mat4` (no unit) | `LocalFactors` (no unit) | Splits a two-qubit gate that does not entangle into its two one-qubit gates. |
| `unitarityDefect` | `d: Int` (no unit), `u: [Double]` (no unit) | `Double` (no unit) | Tells you how far a matrix is from a valid gate. |
| `traceOverlap` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Complex` (no unit) | Gives one complex number that tells how much two gates agree. |
| `processFidelity` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Double` (no unit) | Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. |
| `averageGateFidelity` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Double` (no unit) | Gives the average score of a real gate over all input states. |
| `averageGateInfidelity` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Double` (no unit) | Gives the size of the error of a real gate, as a number near 0 when the gate is good. |
| `frobeniusDistance` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Double` (no unit) | Tells you how far apart two gates are, as a plain distance. |
| `phaseInvariantDistance` | `d: Int` (no unit), `u: [Double]` (no unit), `v: [Double]` (no unit) | `Double` (no unit) | Tells you how far apart two gates are, and it ignores the global phase. |
| `specialUnitary` | `u: Mat4` (no unit) | `SpecialUnitary` (no unit) | Removes the global phase of a two-qubit gate, so that its determinant is 1. |
| `xyxAngles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. |
| `xzxAngles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase. |
| `yzyAngles` | `u: Mat2` (no unit) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase. |
| `zsxAngles` | `u: Mat2` (no unit) | `[Double]` (radian) | Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. |
| `psxAngles` | `u: Mat2` (no unit) | `[Double]` (radian) | Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). |
| `rxx` | `theta: Double` (radian) | `Mat4` (no unit) | Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give. |
| `ryy` | `theta: Double` (radian) | `Mat4` (no unit) | Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give. |
| `rzz` | `theta: Double` (radian) | `Mat4` (no unit) | Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give. |
| `cphase` | `phi: Double` (radian) | `Mat4` (no unit) | Calls rm_unitary_cphase. |
| `fsim` | `theta: Double` (radian), `phi: Double` (radian) | `Mat4` (no unit) | Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. |
| `controlled` | `u: Mat2` (no unit) | `Mat4` (no unit) | Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1. |
| `entanglingPowerFromWeyl` | `c: [Double]` (radian) | `Double` (no unit) | Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind). |
| `entanglingPower` | `u: Mat4` (no unit) | `Double` (no unit) | Tells how much a two-qubit gate entangles the qubits. |
| `locallyEquivalent` | `u: Mat4` (no unit), `v: Mat4` (no unit), `tol: Double` (no unit) | `Bool` (no unit) | Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after. |
| `operatorSchmidtFromWeyl` | `c: [Double]` (radian) | `[Double]` (no unit) | Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. |
| `operatorEntanglementFromWeyl` | `c: [Double]` (radian) | `Double` (no unit) | Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. |
| `operatorEntanglement` | `u: Mat4` (no unit) | `Double` (no unit) | Gives the operator entanglement of a two-qubit gate. |
| `diamondDistanceOneQubit` | `u: Mat2` (no unit), `v: Mat2` (no unit) | `Double` (no unit) | Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. |
| `canonicalOverlap` | `c: [Double]` (radian), `e: [Double]` (radian) | `Complex` (no unit) | Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates. |
| `canonicalProcessFidelity` | `c: [Double]` (radian), `e: [Double]` (radian) | `Double` (no unit) | Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1. |
| `canonicalAverageGateInfidelity` | `c: [Double]` (radian), `e: [Double]` (radian) | `Double` (no unit) | Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. |
| `threeCnotAngles` | `c: [Double]` (radian) | `[Double]` (radian) | Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give. |
| `threeCnotCircuit` | `angles: [Double]` (radian) | `Mat4` (no unit) | Builds the matrix of the three-CNOT circuit from its three angles. |
| `synthesize` | `u: Mat4` (no unit) | `Mat4` (no unit) | Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. |
| `mirrorWeylCoordinates` | `u: Mat4` (no unit) | `[Double]` (radian) | Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate). |
| `mirrorFromWeyl` | `c: [Double]` (radian) | `[Double]` (no unit) | Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate. |
| `cnotCountFromWeyl` | `c: [Double]` (radian), `tol: Double` (no unit) | `Int` (no unit) | Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates. |
| `cnotCount` | `u: Mat4` (no unit), `tol: Double` (no unit) | `Int` (no unit) | Tells how many CNOT gates a two-qubit gate needs (0 to 3). |
| `isPerfectEntangler` | `c: [Double]` (radian) | `Bool` (no unit) | Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates. |
| `diamondDistanceFromPhases` | `phases: [Double]` (radian) | `Double` (no unit) | Gives the diamond distance between a gate and the identity from the eigenphases of the gate. |

### `rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `rx(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `ry(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `rz(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `u3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `u3(theta: Double, phi: Double, lambda: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `canonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `canonicalGate(a: Double, b: Double, c: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `kron(a: Mat2, b: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `zyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `zyzAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `u3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `u3Angles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `zxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `zxzAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `magicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `magicBasis(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `fromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `fromMagicBasis(y: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `symmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `symmetricUnitaryEigen(m: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `weylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `weylChamber(phases: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `weylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `weylCoordinates(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `makhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `makhlinInvariants(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `makhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `makhlinFromWeyl(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `kakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `kakDecompose(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `kronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `kronFactor(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `unitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `unitarityDefect(d: Int, u: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `traceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `traceOverlap(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `processFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `processFidelity(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `averageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `averageGateFidelity(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `averageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `averageGateInfidelity(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `frobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `frobeniusDistance(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `phaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `phaseInvariantDistance(d: Int, u: [Double], v: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `specialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `specialUnitary(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `xyxAngles`

**In plain words:** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. Use it when a machine can turn only about these axes.

- **Call:** `xyxAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `xzxAngles`

**In plain words:** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.

- **Call:** `xzxAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `yzyAngles`

**In plain words:** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.

- **Call:** `yzyAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `zsxAngles`

**In plain words:** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. It gives the angles a2, a1, a0 and a global phase.

- **Call:** `zsxAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `psxAngles`

**In plain words:** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). It gives the angles a2, a1, a0 and a global phase.

- **Call:** `psxAngles(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `rxx`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.

- **Call:** `rxx(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `ryy`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.

- **Call:** `ryy(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `rzz`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.

- **Call:** `rzz(theta: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `fsim`

**In plain words:** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. Many superconducting machines run it.

- **Call:** `fsim(theta: Double, phi: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `controlled`

**In plain words:** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.

- **Call:** `controlled(u: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `entanglingPowerFromWeyl`

**In plain words:** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).

- **Call:** `entanglingPowerFromWeyl(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `entanglingPower`

**In plain words:** Tells how much a two-qubit gate entangles the qubits. It is 0 for a gate that makes no entanglement.

- **Call:** `entanglingPower(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `locallyEquivalent`

**In plain words:** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.

- **Call:** `locallyEquivalent(u: Mat4, v: Mat4, tol: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `operatorSchmidtFromWeyl`

**In plain words:** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. They show how the gate splits into one-qubit parts.

- **Call:** `operatorSchmidtFromWeyl(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `operatorEntanglementFromWeyl`

**In plain words:** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. It is 0 for a gate of two one-qubit gates.

- **Call:** `operatorEntanglementFromWeyl(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `operatorEntanglement`

**In plain words:** Gives the operator entanglement of a two-qubit gate. It is 0 for a gate of two one-qubit gates.

- **Call:** `operatorEntanglement(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `diamondDistanceOneQubit`

**In plain words:** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. Use it for a worst-case error.

- **Call:** `diamondDistanceOneQubit(u: Mat2, v: Mat2)`. The `Float` form takes `Float` values and gives the `F` types.

### `canonicalOverlap`

**In plain words:** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.

- **Call:** `canonicalOverlap(c: [Double], e: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `canonicalProcessFidelity`

**In plain words:** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.

- **Call:** `canonicalProcessFidelity(c: [Double], e: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `canonicalAverageGateInfidelity`

**In plain words:** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. It stays exact when the error is very small.

- **Call:** `canonicalAverageGateInfidelity(c: [Double], e: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `threeCnotAngles`

**In plain words:** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.

- **Call:** `threeCnotAngles(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `threeCnotCircuit`

**In plain words:** Builds the matrix of the three-CNOT circuit from its three angles.

- **Call:** `threeCnotCircuit(angles: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `synthesize`

**In plain words:** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. Use it to check a decomposition.

- **Call:** `synthesize(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `mirrorWeylCoordinates`

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).

- **Call:** `mirrorWeylCoordinates(u: Mat4)`. The `Float` form takes `Float` values and gives the `F` types.

### `mirrorFromWeyl`

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.

- **Call:** `mirrorFromWeyl(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `cnotCountFromWeyl`

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.

- **Call:** `cnotCountFromWeyl(c: [Double], tol: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `cnotCount`

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3).

- **Call:** `cnotCount(u: Mat4, tol: Double)`. The `Float` form takes `Float` values and gives the `F` types.

### `isPerfectEntangler`

**In plain words:** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.

- **Call:** `isPerfectEntangler(c: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

### `diamondDistanceFromPhases`

**In plain words:** Gives the diamond distance between a gate and the identity from the eigenphases of the gate.

- **Call:** `diamondDistanceFromPhases(phases: [Double])`. The `Float` form takes `Float` values and gives the `F` types.

<!-- functions: end -->

## Functions that cannot be called this way

These functions of the C header have no Swift function. The package decodes the status itself, so a status number never reaches you.

| C function | Reason |
| --- | --- |
| `rm_unitary_error_kind` | The package calls it inside and turns the status into `UnitaryErrorKind`. |
| `rm_unitary_error_kind_name` | It is the property `kindName` of `UnitaryError`. |

The function `rm_unitary_version` is `version()`.

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. The batch functions and the kernel switches exist in the Rust crate only; the C library does not export them.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
