# ricemath-unitary for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-unitary/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-unitary/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-unitary/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-unitary/blob/main/vb/README.md)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
Visual Basic has no wrapper of its own. A Visual Basic program for .NET calls the assembly `RiceMath.Unitary` of the C# package, and this page shows how.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, read the page [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md).

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/vb). The page [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) describes the assembly in full.

## Install

Install with `dotnet add package RiceMath.Unitary --version 0.1.2`. If this version is unavailable, build it from the source using the steps in Install above.

1. Build the C library: `cargo build --release -p ricemath-unitary-capi`. The file is `libricemath_unitary_capi.so` on Linux, `libricemath_unitary_capi.dylib` on macOS and `ricemath_unitary_capi.dll` on Windows.
2. Add a project reference to the assembly in your `.vbproj` file: `<ProjectReference Include="csharp/src/RiceMath.Unitary.csproj" />`.
3. Set the environment variable `RICEMATH_UNITARY_LIB` to the full path of the C library file.
4. In your code, write `Imports RiceMath.Unitary`.

The folder `vb/example` has a project that you can copy.

## Example

This program builds a gate, reads its Weyl coordinates, counts the CNOT gates it needs and reads the Euler angles of a one-qubit gate. The last call fails on purpose.

<!-- example program: vb/example/Program.vb -->
```vb
Imports System
Imports System.Globalization
Imports RiceMath.Unitary

Module Program
    Function Fmt(x As Double) As String
        Return (Math.Round(x, 6) + 0.0).ToString("F6", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim gate As Mat4 = UnitaryLibrary.CanonicalGate(Math.PI / 4, 0, 0)
        Dim weyl As Double() = UnitaryLibrary.WeylCoordinates(gate)
        Console.WriteLine("Weyl coordinates: " & Fmt(weyl(0)) & " " & Fmt(weyl(1)) & " " & Fmt(weyl(2)))
        Console.WriteLine("CNOT count: " & UnitaryLibrary.CnotCount(gate, 0.000000001).ToString(CultureInfo.InvariantCulture))
        Dim angles As EulerAngles = UnitaryLibrary.ZyzAngles(UnitaryLibrary.Ry(Math.PI / 2))
        Console.WriteLine("ZYZ angles: " & Fmt(angles.Theta) & " " & Fmt(angles.Phi) & " " & Fmt(angles.Lambda))
        Try
            UnitaryLibrary.ZyzAngles(New Mat2(New Double(7) {}))
        Catch e As UnitaryException
            Console.WriteLine("Error kind: " & e.Kind.ToString() & ", field: " & e.Field)
        End Try
    End Sub
End Module
```

<!-- expected output of vb/example/Program.vb -->
```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT count: 1
ZYZ angles: 1.570796 0.000000 0.000000
Error kind: InvalidInput, field: u
```

## Numbers and matrices

- Angles and phases are in radians.
- A matrix is a `Mat2` (2 by 2) or a `Mat4` (4 by 4). Each holds `ReIm`, the real and imaginary part of every entry, row by row. Make one with `New Mat2(values)`. The two-qubit basis order is `2 q0 + q1`.
- A `Single` call takes `Single` arguments and gives `Mat2F`, `Mat4F` and the other types that end in `F`, or `Single()`.
- A result of three or four numbers is a `Double()`.
- Visual Basic cannot hold a `ReadOnlySpan` in a variable. Where the C# method takes a span, pass a `Double()` straight into the call.

## Errors

A call that the library rejects throws `UnitaryException`. The program does not stop. You read the parts of the error:

- `Kind`: the kind of the error: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
- `Field`: the name of the bad input. `Reason`: a short text. `Position`: the place of the bad argument, or nothing.

```vb
Try
    UnitaryLibrary.Rx(Double.NaN)
Catch e As UnitaryException
    Console.WriteLine(e.Kind.ToString() & " " & e.Field)
End Try
```

No function of this library gives a measured number with a standard deviation, so there is no such result to read.

## Functions

Each line is one function. The `Single` form has the same name and takes `Single` inputs.

<!-- functions-table: begin -->

| Function | Inputs | Result | What it does |
| --- | --- | --- | --- |
| `WeylChamber` | `phases As Double()` | `ChamberReduction` with `Theta`, `Raw`, `C` (the three Weyl coordinates) and `Moves` | Moves four phases into the Weyl chamber and gives the three coordinates of the gate. |
| `FrobeniusDistance` | `d As Integer, u As Double(), v As Double()` | a `Double` | Tells you how far apart two gates are, as a plain distance. |
| `PhaseInvariantDistance` | `d As Integer, u As Double(), v As Double()` | a `Double` | Tells you how far apart two gates are, and it ignores the global phase. |
| `ZxzAngles` | `u As Mat2` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. |
| `U3Angles` | `u As Mat2` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Gives the three angles that you need for the `u3` gate to make the same gate. |
| `ZyzAngles` | `u As Mat2` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. |
| `AverageGateFidelity` | `d As Integer, u As Double(), v As Double()` | a `Double` | Gives the average score of a real gate over all input states. |
| `AverageGateInfidelity` | `d As Integer, u As Double(), v As Double()` | a `Double` | Gives the size of the error of a real gate, as a number near 0 when the gate is good. |
| `ProcessFidelity` | `d As Integer, u As Double(), v As Double()` | a `Double` | Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. |
| `CanonicalGate` | `a As Double, b As Double, c As Double` | `Mat4`, a 4 by 4 matrix | Builds the core part of a two-qubit gate from three numbers. |
| `Kron` | `a As Mat2, b As Mat2` | `Mat4`, a 4 by 4 matrix | Puts two one-qubit gates side by side and gives one two-qubit gate. |
| `Rx` | `theta As Double` | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the X axis by an angle that you give. |
| `Ry` | `theta As Double` | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the Y axis by an angle that you give. |
| `Rz` | `theta As Double` | `Mat2`, a 2 by 2 matrix | Builds the gate that turns one qubit about the Z axis by an angle that you give. |
| `U3` | `theta As Double, phi As Double, lambda As Double` | `Mat2`, a 2 by 2 matrix | Builds any one-qubit gate from three angles. |
| `MakhlinFromWeyl` | `c As Double()` | a `Double()` of 3 numbers | Turns the three Weyl coordinates of a gate into its three Makhlin numbers. |
| `MakhlinInvariants` | `u As Mat4` | a `Double()` of 3 numbers | Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. |
| `KakDecompose` | `u As Mat4` | `KakDecomposition` with `Phase`, `A0`, `A1`, `C`, `B0` and `B1` | Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. |
| `KronFactor` | `u As Mat4` | `LocalFactors` with `Phase`, `A` and `B` | Splits a two-qubit gate that does not entangle into its two one-qubit gates. |
| `TraceOverlap` | `d As Integer, u As Double(), v As Double()` | `Complex` (`Real` and `Imaginary`) | Gives one complex number that tells how much two gates agree. |
| `UnitarityDefect` | `d As Integer, u As Double()` | a `Double` | Tells you how far a matrix is from a valid gate. |
| `FromMagicBasis` | `y As Mat4` | `Mat4`, a 4 by 4 matrix | Takes a gate that is written in the magic basis and gives it back in the usual basis. |
| `MagicBasis` | `u As Mat4` | `Mat4`, a 4 by 4 matrix | Writes a two-qubit gate in the magic basis. |
| `SpecialUnitary` | `u As Mat4` | `SpecialUnitary` with `X` and `G` | Removes the global phase of a two-qubit gate, so that its determinant is 1. |
| `SymmetricUnitaryEigen` | `m As Mat4` | `SymmetricEigen` with `Phases` (4) and `O` (16 numbers, row by row) | Finds the hidden phases of a symmetric two-qubit matrix. |
| `WeylCoordinates` | `u As Mat4` | a `Double()` of 3 numbers | Tells where a two-qubit gate is in the Weyl chamber. |

<!-- functions-table: end -->

### `WeylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

Call it as `UnitaryLibrary.WeylChamber(phases As Double())`. The table above has the inputs and the result.

### `FrobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

Call it as `UnitaryLibrary.FrobeniusDistance(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `PhaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

Call it as `UnitaryLibrary.PhaseInvariantDistance(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `ZxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

Call it as `UnitaryLibrary.ZxzAngles(u As Mat2)`. The table above has the inputs and the result.

### `U3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

Call it as `UnitaryLibrary.U3Angles(u As Mat2)`. The table above has the inputs and the result.

### `ZyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

Call it as `UnitaryLibrary.ZyzAngles(u As Mat2)`. The table above has the inputs and the result.

### `AverageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

Call it as `UnitaryLibrary.AverageGateFidelity(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `AverageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

Call it as `UnitaryLibrary.AverageGateInfidelity(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `ProcessFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

Call it as `UnitaryLibrary.ProcessFidelity(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `CanonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

Call it as `UnitaryLibrary.CanonicalGate(a As Double, b As Double, c As Double)`. The table above has the inputs and the result.

### `Kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

Call it as `UnitaryLibrary.Kron(a As Mat2, b As Mat2)`. The table above has the inputs and the result.

### `Rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

Call it as `UnitaryLibrary.Rx(theta As Double)`. The table above has the inputs and the result.

### `Ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

Call it as `UnitaryLibrary.Ry(theta As Double)`. The table above has the inputs and the result.

### `Rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

Call it as `UnitaryLibrary.Rz(theta As Double)`. The table above has the inputs and the result.

### `U3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

Call it as `UnitaryLibrary.U3(theta As Double, phi As Double, lambda As Double)`. The table above has the inputs and the result.

### `MakhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

Call it as `UnitaryLibrary.MakhlinFromWeyl(c As Double())`. The table above has the inputs and the result.

### `MakhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

Call it as `UnitaryLibrary.MakhlinInvariants(u As Mat4)`. The table above has the inputs and the result.

### `KakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

Call it as `UnitaryLibrary.KakDecompose(u As Mat4)`. The table above has the inputs and the result.

### `KronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

Call it as `UnitaryLibrary.KronFactor(u As Mat4)`. The table above has the inputs and the result.

### `TraceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

Call it as `UnitaryLibrary.TraceOverlap(d As Integer, u As Double(), v As Double())`. The table above has the inputs and the result.

### `UnitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

Call it as `UnitaryLibrary.UnitarityDefect(d As Integer, u As Double())`. The table above has the inputs and the result.

### `FromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

Call it as `UnitaryLibrary.FromMagicBasis(y As Mat4)`. The table above has the inputs and the result.

### `MagicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

Call it as `UnitaryLibrary.MagicBasis(u As Mat4)`. The table above has the inputs and the result.

### `SpecialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

Call it as `UnitaryLibrary.SpecialUnitary(u As Mat4)`. The table above has the inputs and the result.

### `SymmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

Call it as `UnitaryLibrary.SymmetricUnitaryEigen(m As Mat4)`. The table above has the inputs and the result.

### `WeylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

Call it as `UnitaryLibrary.WeylCoordinates(u As Mat4)`. The table above has the inputs and the result.

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. The batch functions and the kernel switches exist in the Rust crate only; the C library does not export them.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **Unreleased:** the first Visual Basic page, with an example project that calls the C# assembly. Install with `dotnet add package RiceMath.Unitary --version 0.1.2`. If unavailable, build it from the source using the steps in Install above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
