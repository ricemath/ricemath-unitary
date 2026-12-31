# ricemath-unitary for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-unitary/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-unitary/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-unitary/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-unitary/blob/main/vb/README.md)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
This package does that work for gates on one quantum bit (a qubit) and on two qubits.
It gives each function in `double` and in `float` (32-bit) form.
It calls the native C library of ricemath-unitary with the FFI extension of PHP.
It needs no other package.

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/php).

## Install

You need PHP 8.2 or later with the extension `ffi`, and the native library `libricemath_unitary_capi` (the file name is `ricemath_unitary_capi.dll` on Windows and `libricemath_unitary_capi.dylib` on macOS).
Install with `composer require ricemath/unitary`. If the registry does not have this version, build it from the source:

1. Build the native library once: `cargo build --release -p ricemath-unitary-capi`.
2. Copy the folder `php/` of the repository into your project, for example to `libs/ricemath-unitary-php`.
3. Add the folder as a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "libs/ricemath-unitary-php"}],
    "require": {"ricemath/unitary": "*@dev"}
}
```

4. Run `composer update ricemath/unitary`.
5. Tell the package where the native file is. The package looks in this order:
   1. the file named by the environment variable `RICEMATH_UNITARY_LIB`,
   2. the folder `lib/` of the package (copy the native file there),
   3. the system library path.

When no place works, the exception names each place that it tried.

## The FFI setting and a web server

The command line allows FFI by default. A web server does not: the setting `ffi.enable` is `preload` by default, and then FFI works only in the command line and in a preloaded script.
For a web server, use one of these two ways:

- Set `ffi.enable=1` in `php.ini`. Any script can then use FFI.
- Keep `ffi.enable=preload` and set `opcache.preload` to a script of yours that loads the package, for example `require '/path/to/vendor/autoload.php';` followed by `RiceMath\Unitary\Library::ffi();`. This is safer, because only the preloaded script can call FFI.

The package loads the native library on the first call, one time for each process.

## Example

The example builds a CNOT-like gate, finds its Weyl coordinates, counts the CNOT gates it needs, checks a one-qubit gate and then shows an error.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Unitary\Unitary;
use RiceMath\Unitary\UnitaryException;

$gate = Unitary::canonicalGate(M_PI / 4, 0.0, 0.0);
$weyl = Unitary::weylCoordinates($gate);
printf("Weyl coordinates: %.6f %.6f %.6f\n", $weyl[0], $weyl[1] + 0.0, $weyl[2] + 0.0);
echo 'CNOT gates needed: ', Unitary::cnotCount($gate, 1e-9), "\n";
$rx = Unitary::rx(M_PI / 2);
printf("Defect of rx(pi/2): %.6f\n", Unitary::unitarityDefect(2, $rx->data));
try {
    Unitary::rx(NAN);
} catch (UnitaryException $e) {
    echo 'Error kind: ', $e->kind->name, "\n";
    echo 'Field: ', $e->field, "\n";
    echo 'Reason: ', $e->reason, "\n";
}
```

<!-- expected output of the example -->

```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT gates needed: 1
Defect of rx(pi/2): 0.000000
Error kind: InvalidInput
Field: theta
Reason: must be finite
```

## Numbers and matrices

- Angles and phases are in radians.
- A matrix is a `Matrix` object (2 by 2 or 4 by 4). `$m->dim` is 2 or 4. `$m->data` is a list of the real and imaginary part of every entry, row by row. `$m->re($row, $col)` and `$m->im($row, $col)` read one entry. The two-qubit basis order is `2 q0 + q1`. A `Matrix` with a wrong number of values throws an exception when you make it.
- A function with the argument `$d` takes a flat list of `d * d` complex numbers, given as `re, im` pairs (`2 * d * d` numbers), with `1 <= d <= 16`.
- A list of three or four numbers (`$c`, `$angles`) is a plain PHP array of `float` values with exactly that length.
- The `float` form of a function has the name of the `double` form with `F32` at the end, for example `rx` and `rxF32`. Both take and give PHP `float` values. The `F32` form does its work in 32-bit numbers.
- Results are `readonly` objects. A result of three or four numbers is an array.
- A function with two results gives an object with one field for each result.

## Errors

A call that the library refuses throws `RiceMath\Unitary\UnitaryException`. It extends `RuntimeException`. The process does not stop.
The status number of the library never reaches you. You read the fields instead:

- `kind`: a value of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, or `Load` when the native library cannot be loaded.
- `argumentIndex`: the zero-based place of the bad argument, or -1.
- `field`: the name of the bad field. `reason`: a short text.
- `expected`, `found` and `index`: counts, when the library sets them (else `null`).
- `expectedValue` and `foundValue`: numbers, when the library sets them (else `null`).

The package checks the length and the type of each list and each `Matrix` before the call. It throws the same exception with the kind `InvalidInput` and the name of the argument.

```php
try {
    Unitary::rx(NAN);
} catch (UnitaryException $e) {
    echo $e->kind->name, ' ', $e->field, ' ', $e->reason, "\n";
}
```

```text
InvalidInput theta must be finite
```

## Results with a standard deviation

No function of this library gives a result with a standard deviation or a note about uncertainty. Each function gives exact numbers for the numbers that you give. So the package has no type for an uncertain value.

## Threads and memory

Every call makes its own C data, and PHP frees it when the call ends. The library keeps no state.

## Functions

Each function is a static method of `RiceMath\Unitary\Unitary` in lowerCamelCase. `rx` and `rxF32` are the two forms of one function; they share one line in the table.

<!-- functions:begin -->

### `rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary::rx(...)` and `Unitary::rxF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary::ry(...)` and `Unitary::ryF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary::rz(...)` and `Unitary::rzF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `u3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `Unitary::u3(...)` and `Unitary::u3F32(...)`.
- **Inputs:** `float $theta` (radian), `float $phi` (radian), `float $lambda` (radian).
- **Result:** `Matrix` (none).

### `canonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `Unitary::canonicalGate(...)` and `Unitary::canonicalGateF32(...)`.
- **Inputs:** `float $a` (radian), `float $b` (radian), `float $c` (radian).
- **Result:** `Matrix` (none).

### `kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `Unitary::kron(...)` and `Unitary::kronF32(...)`.
- **Inputs:** `Matrix $a` (radian), `Matrix $b` (radian).
- **Result:** `Matrix` (none).

### `zyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Unitary::zyzAngles(...)` and `Unitary::zyzAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `u3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `Unitary::u3Angles(...)` and `Unitary::u3AnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `zxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Unitary::zxzAngles(...)` and `Unitary::zxzAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `magicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `Unitary::magicBasis(...)` and `Unitary::magicBasisF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `Matrix` (none).

### `fromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `Unitary::fromMagicBasis(...)` and `Unitary::fromMagicBasisF32(...)`.
- **Inputs:** `Matrix $y` (none).
- **Result:** `Matrix` (none).

### `symmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `Unitary::symmetricUnitaryEigen(...)` and `Unitary::symmetricUnitaryEigenF32(...)`.
- **Inputs:** `Matrix $m` (none).
- **Result:** `SymmetricEigen` (none).

### `weylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `Unitary::weylChamber(...)` and `Unitary::weylChamberF32(...)`.
- **Inputs:** `array $phases` (radian).
- **Result:** `ChamberReduction` (radian).

### `weylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `Unitary::weylCoordinates(...)` and `Unitary::weylCoordinatesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `array` (radian).

### `makhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `Unitary::makhlinInvariants(...)` and `Unitary::makhlinInvariantsF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `array` (none).

### `makhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `Unitary::makhlinFromWeyl(...)` and `Unitary::makhlinFromWeylF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `array` (radian).

### `kakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `Unitary::kakDecompose(...)` and `Unitary::kakDecomposeF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `KakDecomposition` (radian).

### `kronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `Unitary::kronFactor(...)` and `Unitary::kronFactorF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `LocalFactors` (none).

### `unitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `Unitary::unitarityDefect(...)` and `Unitary::unitarityDefectF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none).
- **Result:** `float` (none).

### `traceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `Unitary::traceOverlap(...)` and `Unitary::traceOverlapF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `Complex` (none).

### `processFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `Unitary::processFidelity(...)` and `Unitary::processFidelityF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `float` (none).

### `averageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `Unitary::averageGateFidelity(...)` and `Unitary::averageGateFidelityF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `float` (none).

### `averageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `Unitary::averageGateInfidelity(...)` and `Unitary::averageGateInfidelityF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `float` (none).

### `frobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `Unitary::frobeniusDistance(...)` and `Unitary::frobeniusDistanceF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `float` (none).

### `phaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `Unitary::phaseInvariantDistance(...)` and `Unitary::phaseInvariantDistanceF32(...)`.
- **Inputs:** `int $d` (none), `array $u` (none), `array $v` (none).
- **Result:** `float` (none).

### `specialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `Unitary::specialUnitary(...)` and `Unitary::specialUnitaryF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `Matrix`, `float` (none).

### `xyxAngles`

**In plain words:** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. Use it when a machine can turn only about these axes.

- **Call:** `Unitary::xyxAngles(...)` and `Unitary::xyxAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `xzxAngles`

**In plain words:** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.

- **Call:** `Unitary::xzxAngles(...)` and `Unitary::xzxAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `yzyAngles`

**In plain words:** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.

- **Call:** `Unitary::yzyAngles(...)` and `Unitary::yzyAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `EulerAngles` (radian).

### `zsxAngles`

**In plain words:** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. It gives the angles a2, a1, a0 and a global phase.

- **Call:** `Unitary::zsxAngles(...)` and `Unitary::zsxAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `array` (radian).

### `psxAngles`

**In plain words:** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). It gives the angles a2, a1, a0 and a global phase.

- **Call:** `Unitary::psxAngles(...)` and `Unitary::psxAnglesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `array` (radian).

### `rxx`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.

- **Call:** `Unitary::rxx(...)` and `Unitary::rxxF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `ryy`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.

- **Call:** `Unitary::ryy(...)` and `Unitary::ryyF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `rzz`

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.

- **Call:** `Unitary::rzz(...)` and `Unitary::rzzF32(...)`.
- **Inputs:** `float $theta` (radian).
- **Result:** `Matrix` (none).

### `cphase`

**In plain words:** Calls the C function `rm_unitary_cphase`. The function list has no text for it.

- **Call:** `Unitary::cphase(...)` and `Unitary::cphaseF32(...)`.
- **Inputs:** `float $phi` (radian).
- **Result:** `Matrix` (none).

### `fsim`

**In plain words:** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. Many superconducting machines run it.

- **Call:** `Unitary::fsim(...)` and `Unitary::fsimF32(...)`.
- **Inputs:** `float $theta` (radian), `float $phi` (radian).
- **Result:** `Matrix` (none).

### `controlled`

**In plain words:** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.

- **Call:** `Unitary::controlled(...)` and `Unitary::controlledF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `Matrix` (none).

### `entanglingPowerFromWeyl`

**In plain words:** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).

- **Call:** `Unitary::entanglingPowerFromWeyl(...)` and `Unitary::entanglingPowerFromWeylF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `float` (radian).

### `entanglingPower`

**In plain words:** Tells how much a two-qubit gate entangles the qubits. It is 0 for a gate that makes no entanglement.

- **Call:** `Unitary::entanglingPower(...)` and `Unitary::entanglingPowerF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `float` (none).

### `locallyEquivalent`

**In plain words:** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.

- **Call:** `Unitary::locallyEquivalent(...)` and `Unitary::locallyEquivalentF32(...)`.
- **Inputs:** `Matrix $u` (none), `Matrix $v` (none), `float $tol` (none).
- **Result:** `bool` (none).

### `operatorSchmidtFromWeyl`

**In plain words:** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. They show how the gate splits into one-qubit parts.

- **Call:** `Unitary::operatorSchmidtFromWeyl(...)` and `Unitary::operatorSchmidtFromWeylF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `array` (radian).

### `operatorEntanglementFromWeyl`

**In plain words:** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. It is 0 for a gate of two one-qubit gates.

- **Call:** `Unitary::operatorEntanglementFromWeyl(...)` and `Unitary::operatorEntanglementFromWeylF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `float` (radian).

### `operatorEntanglement`

**In plain words:** Gives the operator entanglement of a two-qubit gate. It is 0 for a gate of two one-qubit gates.

- **Call:** `Unitary::operatorEntanglement(...)` and `Unitary::operatorEntanglementF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `float` (none).

### `diamondDistanceOneQubit`

**In plain words:** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. Use it for a worst-case error.

- **Call:** `Unitary::diamondDistanceOneQubit(...)` and `Unitary::diamondDistanceOneQubitF32(...)`.
- **Inputs:** `Matrix $u` (none), `Matrix $v` (none).
- **Result:** `float` (none).

### `canonicalOverlap`

**In plain words:** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.

- **Call:** `Unitary::canonicalOverlap(...)` and `Unitary::canonicalOverlapF32(...)`.
- **Inputs:** `array $c` (radian), `array $e` (radian).
- **Result:** `Complex` (none).

### `canonicalProcessFidelity`

**In plain words:** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.

- **Call:** `Unitary::canonicalProcessFidelity(...)` and `Unitary::canonicalProcessFidelityF32(...)`.
- **Inputs:** `array $c` (radian), `array $e` (radian).
- **Result:** `float` (none).

### `canonicalAverageGateInfidelity`

**In plain words:** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. It stays exact when the error is very small.

- **Call:** `Unitary::canonicalAverageGateInfidelity(...)` and `Unitary::canonicalAverageGateInfidelityF32(...)`.
- **Inputs:** `array $c` (radian), `array $e` (radian).
- **Result:** `float` (none).

### `threeCnotAngles`

**In plain words:** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.

- **Call:** `Unitary::threeCnotAngles(...)` and `Unitary::threeCnotAnglesF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `array` (radian).

### `threeCnotCircuit`

**In plain words:** Builds the matrix of the three-CNOT circuit from its three angles.

- **Call:** `Unitary::threeCnotCircuit(...)` and `Unitary::threeCnotCircuitF32(...)`.
- **Inputs:** `array $angles` (radian).
- **Result:** `Matrix` (none).

### `synthesize`

**In plain words:** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. Use it to check a decomposition.

- **Call:** `Unitary::synthesize(...)` and `Unitary::synthesizeF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `Matrix` (none).

### `mirrorWeylCoordinates`

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).

- **Call:** `Unitary::mirrorWeylCoordinates(...)` and `Unitary::mirrorWeylCoordinatesF32(...)`.
- **Inputs:** `Matrix $u` (none).
- **Result:** `array` (radian).

### `mirrorFromWeyl`

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.

- **Call:** `Unitary::mirrorFromWeyl(...)` and `Unitary::mirrorFromWeylF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `array` (radian).

### `cnotCountFromWeyl`

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.

- **Call:** `Unitary::cnotCountFromWeyl(...)` and `Unitary::cnotCountFromWeylF32(...)`.
- **Inputs:** `array $c` (radian), `float $tol` (none).
- **Result:** `int` (radian).

### `cnotCount`

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3).

- **Call:** `Unitary::cnotCount(...)` and `Unitary::cnotCountF32(...)`.
- **Inputs:** `Matrix $u` (none), `float $tol` (none).
- **Result:** `int` (none).

### `isPerfectEntangler`

**In plain words:** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.

- **Call:** `Unitary::isPerfectEntangler(...)` and `Unitary::isPerfectEntanglerF32(...)`.
- **Inputs:** `array $c` (radian).
- **Result:** `bool` (none).

### `diamondDistanceFromPhases`

**In plain words:** Gives the diamond distance between a gate and the identity from the eigenphases of the gate.

- **Call:** `Unitary::diamondDistanceFromPhases(...)` and `Unitary::diamondDistanceFromPhasesF32(...)`.
- **Inputs:** `array $phases` (radian).
- **Result:** `float` (none).

| Function | Inputs (unit) | Result (unit) | What it does |
| --- | --- | --- | --- |
| `rx` / `rxF32` | `float $theta` (radian) | `Matrix` (none) | Builds the gate that turns one qubit about the X axis by an angle that you give. |
| `ry` / `ryF32` | `float $theta` (radian) | `Matrix` (none) | Builds the gate that turns one qubit about the Y axis by an angle that you give. |
| `rz` / `rzF32` | `float $theta` (radian) | `Matrix` (none) | Builds the gate that turns one qubit about the Z axis by an angle that you give. |
| `u3` / `u3F32` | `float $theta` (radian), `float $phi` (radian), `float $lambda` (radian) | `Matrix` (none) | Builds any one-qubit gate from three angles. |
| `canonicalGate` / `canonicalGateF32` | `float $a` (radian), `float $b` (radian), `float $c` (radian) | `Matrix` (none) | Builds the core part of a two-qubit gate from three numbers. |
| `kron` / `kronF32` | `Matrix $a` (radian), `Matrix $b` (radian) | `Matrix` (none) | Puts two one-qubit gates side by side and gives one two-qubit gate. |
| `zyzAngles` / `zyzAnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. |
| `u3Angles` / `u3AnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Gives the three angles that you need for the `u3` gate to make the same gate. |
| `zxzAngles` / `zxzAnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. |
| `magicBasis` / `magicBasisF32` | `Matrix $u` (none) | `Matrix` (none) | Writes a two-qubit gate in the magic basis. |
| `fromMagicBasis` / `fromMagicBasisF32` | `Matrix $y` (none) | `Matrix` (none) | Takes a gate that is written in the magic basis and gives it back in the usual basis. |
| `symmetricUnitaryEigen` / `symmetricUnitaryEigenF32` | `Matrix $m` (none) | `SymmetricEigen` (none) | Finds the hidden phases of a symmetric two-qubit matrix. |
| `weylChamber` / `weylChamberF32` | `array $phases` (radian) | `ChamberReduction` (radian) | Moves four phases into the Weyl chamber and gives the three coordinates of the gate. |
| `weylCoordinates` / `weylCoordinatesF32` | `Matrix $u` (none) | `array` (radian) | Tells where a two-qubit gate is in the Weyl chamber. |
| `makhlinInvariants` / `makhlinInvariantsF32` | `Matrix $u` (none) | `array` (none) | Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. |
| `makhlinFromWeyl` / `makhlinFromWeylF32` | `array $c` (radian) | `array` (radian) | Turns the three Weyl coordinates of a gate into its three Makhlin numbers. |
| `kakDecompose` / `kakDecomposeF32` | `Matrix $u` (none) | `KakDecomposition` (radian) | Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. |
| `kronFactor` / `kronFactorF32` | `Matrix $u` (none) | `LocalFactors` (none) | Splits a two-qubit gate that does not entangle into its two one-qubit gates. |
| `unitarityDefect` / `unitarityDefectF32` | `int $d` (none), `array $u` (none) | `float` (none) | Tells you how far a matrix is from a valid gate. |
| `traceOverlap` / `traceOverlapF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `Complex` (none) | Gives one complex number that tells how much two gates agree. |
| `processFidelity` / `processFidelityF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `float` (none) | Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. |
| `averageGateFidelity` / `averageGateFidelityF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `float` (none) | Gives the average score of a real gate over all input states. |
| `averageGateInfidelity` / `averageGateInfidelityF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `float` (none) | Gives the size of the error of a real gate, as a number near 0 when the gate is good. |
| `frobeniusDistance` / `frobeniusDistanceF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `float` (none) | Tells you how far apart two gates are, as a plain distance. |
| `phaseInvariantDistance` / `phaseInvariantDistanceF32` | `int $d` (none), `array $u` (none), `array $v` (none) | `float` (none) | Tells you how far apart two gates are, and it ignores the global phase. |
| `specialUnitary` / `specialUnitaryF32` | `Matrix $u` (none) | `Matrix`, `float` (none) | Removes the global phase of a two-qubit gate, so that its determinant is 1. |
| `xyxAngles` / `xyxAnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. |
| `xzxAngles` / `xzxAnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase. |
| `yzyAngles` / `yzyAnglesF32` | `Matrix $u` (none) | `EulerAngles` (radian) | Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase. |
| `zsxAngles` / `zsxAnglesF32` | `Matrix $u` (none) | `array` (radian) | Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. |
| `psxAngles` / `psxAnglesF32` | `Matrix $u` (none) | `array` (radian) | Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). |
| `rxx` / `rxxF32` | `float $theta` (radian) | `Matrix` (none) | Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give. |
| `ryy` / `ryyF32` | `float $theta` (radian) | `Matrix` (none) | Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give. |
| `rzz` / `rzzF32` | `float $theta` (radian) | `Matrix` (none) | Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give. |
| `cphase` / `cphaseF32` | `float $phi` (radian) | `Matrix` (none) | Calls the C function `rm_unitary_cphase`. |
| `fsim` / `fsimF32` | `float $theta` (radian), `float $phi` (radian) | `Matrix` (none) | Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. |
| `controlled` / `controlledF32` | `Matrix $u` (none) | `Matrix` (none) | Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1. |
| `entanglingPowerFromWeyl` / `entanglingPowerFromWeylF32` | `array $c` (radian) | `float` (radian) | Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind). |
| `entanglingPower` / `entanglingPowerF32` | `Matrix $u` (none) | `float` (none) | Tells how much a two-qubit gate entangles the qubits. |
| `locallyEquivalent` / `locallyEquivalentF32` | `Matrix $u` (none), `Matrix $v` (none), `float $tol` (none) | `bool` (none) | Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after. |
| `operatorSchmidtFromWeyl` / `operatorSchmidtFromWeylF32` | `array $c` (radian) | `array` (radian) | Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. |
| `operatorEntanglementFromWeyl` / `operatorEntanglementFromWeylF32` | `array $c` (radian) | `float` (radian) | Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. |
| `operatorEntanglement` / `operatorEntanglementF32` | `Matrix $u` (none) | `float` (none) | Gives the operator entanglement of a two-qubit gate. |
| `diamondDistanceOneQubit` / `diamondDistanceOneQubitF32` | `Matrix $u` (none), `Matrix $v` (none) | `float` (none) | Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. |
| `canonicalOverlap` / `canonicalOverlapF32` | `array $c` (radian), `array $e` (radian) | `Complex` (none) | Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates. |
| `canonicalProcessFidelity` / `canonicalProcessFidelityF32` | `array $c` (radian), `array $e` (radian) | `float` (none) | Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1. |
| `canonicalAverageGateInfidelity` / `canonicalAverageGateInfidelityF32` | `array $c` (radian), `array $e` (radian) | `float` (none) | Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. |
| `threeCnotAngles` / `threeCnotAnglesF32` | `array $c` (radian) | `array` (radian) | Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give. |
| `threeCnotCircuit` / `threeCnotCircuitF32` | `array $angles` (radian) | `Matrix` (none) | Builds the matrix of the three-CNOT circuit from its three angles. |
| `synthesize` / `synthesizeF32` | `Matrix $u` (none) | `Matrix` (none) | Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. |
| `mirrorWeylCoordinates` / `mirrorWeylCoordinatesF32` | `Matrix $u` (none) | `array` (radian) | Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate). |
| `mirrorFromWeyl` / `mirrorFromWeylF32` | `array $c` (radian) | `array` (radian) | Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate. |
| `cnotCountFromWeyl` / `cnotCountFromWeylF32` | `array $c` (radian), `float $tol` (none) | `int` (radian) | Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates. |
| `cnotCount` / `cnotCountF32` | `Matrix $u` (none), `float $tol` (none) | `int` (none) | Tells how many CNOT gates a two-qubit gate needs (0 to 3). |
| `isPerfectEntangler` / `isPerfectEntanglerF32` | `array $c` (radian) | `bool` (none) | Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates. |
| `diamondDistanceFromPhases` / `diamondDistanceFromPhasesF32` | `array $phases` (radian) | `float` (none) | Gives the diamond distance between a gate and the identity from the eigenphases of the gate. |

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. These functions exist in the Rust crate only; the C library does not export them.

<!-- functions:end -->

## Functions that cannot be called this way

These functions of the C header have no PHP method. The package decodes the status itself, so a status number never reaches you.

| C function | Reason |
| --- | --- |
| `rm_unitary_error_kind` | The package calls it inside and turns the status into `ErrorKind`. |
| `rm_unitary_error_kind_name` | The enum has the names, so no text lookup by number is needed. |

The function `rm_unitary_version` is `Unitary::version()`.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **Unreleased:** the first PHP package. It has every function of the C library, in `double` and `float` form, and errors as `UnitaryException`. Install with `composer require ricemath/unitary`. If unavailable, build it from the source using the steps in Install above.

The PHP source is at [github.com/ricemath/ricemath-unitary/tree/main/php](https://github.com/ricemath/ricemath-unitary/tree/main/php).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
