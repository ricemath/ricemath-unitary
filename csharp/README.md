# ricemath-unitary for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
This assembly, `RiceMath.Unitary`, does that work for gates on one quantum bit (a qubit) and on two qubits.
It gives each function in `double` and in `float`.
It calls the native C library of ricemath-unitary through source-generated P/Invoke (`LibraryImport`).
It uses no other package.

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/csharp).

## Install

Until then, build it from the source. The package is not on NuGet yet.

1. Build the C library: `cargo build --release -p ricemath-unitary-capi`. The file is `libricemath_unitary_capi.so` on Linux, `libricemath_unitary_capi.dylib` on macOS and `ricemath_unitary_capi.dll` on Windows.
2. Build the assembly: `dotnet build csharp/src/RiceMath.Unitary.csproj -c Release`.
3. Add a reference to the project in your own project: `dotnet add reference csharp/src/RiceMath.Unitary.csproj`.
4. Set the environment variable `RICEMATH_UNITARY_LIB` to the full path of the C library file.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Unitary
```

The assembly targets `net10.0`. The package has no dependency on another package.

The package is to hold the C library in `runtimes/<runtime id>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
`win-arm64` is not in the package: the release workflows do not build that platform yet. On it, build the C library yourself and name the file with `RICEMATH_UNITARY_LIB`.

The library is found in this order:

1. The file named by the environment variable `RICEMATH_UNITARY_LIB`.
2. The file next to the program, or in `runtimes/<runtime id>/native/` next to the program.
3. The system search path of the operating system.

When none works, the error names `RICEMATH_UNITARY_LIB` and the expected file name.

## Example

This program builds a gate, reads its Weyl coordinates, counts the CNOT gates it needs and reads the Euler angles of a one-qubit gate. The last call fails on purpose.

```csharp
using System.Globalization;
using RiceMath.Unitary;

CultureInfo c = CultureInfo.InvariantCulture;
Mat4 gate = UnitaryLibrary.CanonicalGate(Math.PI / 4, 0, 0);
double[] weyl = UnitaryLibrary.WeylCoordinates(gate);
Console.WriteLine(string.Create(c, $"Weyl coordinates: {Math.Round(weyl[0], 6) + 0.0:F6} {Math.Round(weyl[1], 6) + 0.0:F6} {Math.Round(weyl[2], 6) + 0.0:F6}"));
Console.WriteLine(string.Create(c, $"CNOT count: {UnitaryLibrary.CnotCount(gate, 1e-9)}"));
EulerAngles angles = UnitaryLibrary.ZyzAngles(UnitaryLibrary.Ry(Math.PI / 2));
Console.WriteLine(string.Create(c, $"ZYZ angles: {angles.Theta:F6} {angles.Phi:F6} {angles.Lambda:F6}"));
try
{
    UnitaryLibrary.ZyzAngles(new Mat2(new double[8]));
}
catch (UnitaryException e)
{
    Console.WriteLine($"Error kind: {e.Kind}, field: {e.Field}");
}
```

<!-- expected output of csharp/tests/ExampleCode.cs -->
```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT count: 1
ZYZ angles: 1.570796 0.000000 0.000000
Error kind: InvalidInput, field: u
```

### F#

```fsharp
open RiceMath.Unitary

let gate = UnitaryLibrary.CanonicalGate(System.Math.PI / 4.0, 0.0, 0.0)
let weyl = UnitaryLibrary.WeylCoordinates(gate)
printfn "Weyl coordinates: %.6f %.6f %.6f" weyl.[0] weyl.[1] weyl.[2]
```

### Visual Basic

```vb
Imports RiceMath.Unitary

Module Program
    Sub Main()
        Dim gate As Mat4 = UnitaryLibrary.CanonicalGate(Math.PI / 4, 0, 0)
        Dim weyl As Double() = UnitaryLibrary.WeylCoordinates(gate)
        Console.WriteLine("Weyl coordinates: {0:F6} {1:F6} {2:F6}", weyl(0), weyl(1), weyl(2))
    End Sub
End Module
```

## Numbers and matrices

- Angles and phases are in radians.
- A matrix is a `Mat2` (2 by 2) or a `Mat4` (4 by 4). Each holds `ReIm`, the real and imaginary part of every entry, row by row. The two-qubit basis order is `2 q0 + q1`.
- A function with the argument `d` takes flat row-by-row spans of `d * d` complex numbers (`2*d*d` numbers, real and imaginary part in turn), with `1 <= d <= 16`.
- A `float` call takes `float` arguments and gives `Mat2F`, `Mat4F` and the other records that end in `F`, or `float[]`.
- Results are `readonly record struct` values. A result of three or four numbers is an array.
- A matrix or span of the wrong length throws `ArgumentException` before the call.
- No function takes a callback, so no exception has to cross a C callback.

## Errors

A call that the library rejects throws `UnitaryException`. The process does not stop.
The status number of the library never reaches you. You read the parts instead:

- `Kind`: an enum `UnitaryErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
- `Position`: the zero-based place of the bad argument, or `null`.
- `Field`: the name of the bad field. `Reason`: a short text.
- `Expected`, `Found` and `Index`: counts, when the library sets them (`ulong?`).
- `ExpectedValue` and `FoundValue`: numbers, when the library sets them (`double?`).

```csharp
try
{
    UnitaryLibrary.Rx(double.NaN);
}
catch (UnitaryException e)
{
    Console.WriteLine($"{e.Kind} {e.Field} {e.Reason}");
}
```

## Threads and memory

Every call is safe on any thread. The library keeps no state. A call takes no memory that you must free.

## Functions

Each function is a static method of `com.ricemath.unitary.Unitary` in lowerCamelCase. `rx(double)` and `rx(float)` are the two forms.


### `Rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `UnitaryLibrary.Rx(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `Ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `UnitaryLibrary.Ry(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `Rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `UnitaryLibrary.Rz(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `U3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `UnitaryLibrary.U3(double theta, double phi, double lambda)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |
  | `phi` | `double` | radian | A number. | Finite. |
  | `lambda` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `CanonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `UnitaryLibrary.CanonicalGate(double a, double b, double c)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `double` | radian | A number. | Finite. |
  | `b` | `double` | radian | A number. | Finite. |
  | `c` | `double` | radian | A number. | Finite. |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `Kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `UnitaryLibrary.Kron(Mat2 a, Mat2 b)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |
  | `b` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `ZyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `UnitaryLibrary.ZyzAngles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `U3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `UnitaryLibrary.U3Angles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `ZxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `UnitaryLibrary.ZxzAngles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `MagicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `UnitaryLibrary.MagicBasis(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `FromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `UnitaryLibrary.FromMagicBasis(Mat4 y)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `SymmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `UnitaryLibrary.SymmetricUnitaryEigen(Mat4 m)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `SymmetricEigen` with `Phases` (4) and `O` (16 numbers, row by row).

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `WeylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `UnitaryLibrary.WeylChamber(ReadOnlySpan<double> phases)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `ReadOnlySpan<double>` | radian | Four phases. | Length 4, finite. |

- **Result:** `ChamberReduction` with `Theta`, `Raw`, `C` (the three Weyl coordinates) and `Moves`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `WeylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `UnitaryLibrary.WeylCoordinates(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `MakhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `UnitaryLibrary.MakhlinInvariants(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `MakhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `UnitaryLibrary.MakhlinFromWeyl(ReadOnlySpan<double> c)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `ReadOnlySpan<double>` | radian | Three coordinates. | Length 3, finite. |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `KakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `UnitaryLibrary.KakDecompose(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `KakDecomposition` with `Phase`, `A0`, `A1`, `C`, `B0` and `B1`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `KronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `UnitaryLibrary.KronFactor(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `LocalFactors` with `Phase`, `A` and `B`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `UnitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `UnitaryLibrary.UnitarityDefect(int d, ReadOnlySpan<double> u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `TraceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `UnitaryLibrary.TraceOverlap(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** `Complex` (`Real` and `Imaginary`).

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `ProcessFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `UnitaryLibrary.ProcessFidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `AverageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `UnitaryLibrary.AverageGateFidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `AverageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `UnitaryLibrary.AverageGateInfidelity(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `FrobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `UnitaryLibrary.FrobeniusDistance(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `PhaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `UnitaryLibrary.PhaseInvariantDistance(int d, ReadOnlySpan<double> u, ReadOnlySpan<double> v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `ReadOnlySpan<double>` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

### `SpecialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `UnitaryLibrary.SpecialUnitary(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `SpecialUnitary` with `X` and `G`.

- **Errors:** `UnitaryException` with the kind `InvalidInput` when an input is not finite or not a valid gate. Some functions throw `NoValue` when the input has no answer.

## More functions

These functions of the C library are in the C# package too. Each has a `double` form and a `float` form.

| Method | Inputs | Result | What it does |
| --- | --- | --- | --- |
| `XyxAngles` | `Mat2 u` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Finds the X-Y-X Euler angles of a one-qubit gate. |
| `XzxAngles` | `Mat2 u` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Finds the X-Z-X Euler angles of a one-qubit gate. |
| `YzyAngles` | `Mat2 u` | `EulerAngles` with `Theta`, `Phi`, `Lambda` and `Phase` | Finds the Y-Z-Y Euler angles of a one-qubit gate. |
| `ZsxAngles` | `Mat2 u` | `ReadOnlySpan<double>` of 4 numbers | Finds the four angles of the Z and square-root-of-X form of a one-qubit gate. |
| `PsxAngles` | `Mat2 u` | `ReadOnlySpan<double>` of 4 numbers | Finds the four angles of the phase and square-root-of-X form of a one-qubit gate. |
| `Rxx` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about X on both qubits. |
| `Ryy` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Y on both qubits. |
| `Rzz` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Z on both qubits. |
| `Cphase` | `double phi` | `Mat4`, a 4 by 4 matrix | Builds the controlled-phase gate. |
| `Fsim` | `double theta, double phi` | `Mat4`, a 4 by 4 matrix | Builds the fSim gate. |
| `Controlled` | `Mat2 u` | `Mat4`, a 4 by 4 matrix | Builds the controlled version of a one-qubit gate. |
| `EntanglingPowerFromWeyl` | `ReadOnlySpan<double> c` | a `double` | Finds the entangling power from Weyl coordinates. |
| `EntanglingPower` | `Mat4 u` | a `double` | Finds the entangling power of a two-qubit gate. |
| `LocallyEquivalent` | `Mat4 u, Mat4 v, double tol` | a `bool` | Tells whether two two-qubit gates differ only by one-qubit gates. |
| `OperatorSchmidtFromWeyl` | `ReadOnlySpan<double> c` | `ReadOnlySpan<double>` of 4 numbers | Finds the four operator Schmidt coefficients from Weyl coordinates. |
| `OperatorEntanglementFromWeyl` | `ReadOnlySpan<double> c` | a `double` | Finds the operator entanglement from Weyl coordinates. |
| `OperatorEntanglement` | `Mat4 u` | a `double` | Finds the operator entanglement of a two-qubit gate. |
| `DiamondDistanceOneQubit` | `Mat2 u, Mat2 v` | a `double` | Finds the diamond distance of two one-qubit gates. |
| `CanonicalOverlap` | `ReadOnlySpan<double> c, ReadOnlySpan<double> e` | `Complex` (`Real` and `Imaginary`) | Finds the overlap of two canonical gates. |
| `CanonicalProcessFidelity` | `ReadOnlySpan<double> c, ReadOnlySpan<double> e` | a `double` | Finds the process fidelity of two canonical gates. |
| `CanonicalAverageGateInfidelity` | `ReadOnlySpan<double> c, ReadOnlySpan<double> e` | a `double` | Finds the average gate infidelity of two canonical gates. |
| `ThreeCnotAngles` | `ReadOnlySpan<double> c` | `ReadOnlySpan<double>` of 3 numbers | Finds the three angles of the three-CNOT circuit of a gate. |
| `ThreeCnotCircuit` | `ReadOnlySpan<double> angles` | `Mat4`, a 4 by 4 matrix | Builds the gate of the three-CNOT circuit from its angles. |
| `Synthesize` | `Mat4 u` | `Mat4`, a 4 by 4 matrix | Rebuilds a two-qubit gate from its KAK parts. |
| `MirrorWeylCoordinates` | `Mat4 u` | `ReadOnlySpan<double>` of 3 numbers | Finds the Weyl coordinates of a gate followed by SWAP. |
| `MirrorFromWeyl` | `ReadOnlySpan<double> c` | `ReadOnlySpan<double>` of 3 numbers | Finds the mirror Weyl coordinates from Weyl coordinates. |
| `CnotCountFromWeyl` | `ReadOnlySpan<double> c, double tol` | a `uint` | Finds the least number of CNOT gates from Weyl coordinates. |
| `CnotCount` | `Mat4 u, double tol` | a `uint` | Finds the least number of CNOT gates for a two-qubit gate. |
| `IsPerfectEntangler` | `ReadOnlySpan<double> c` | a `bool` | Tells whether Weyl coordinates belong to a perfect entangler. |
| `DiamondDistanceFromPhases` | `ReadOnlySpan<double> phases` | a `double` | Finds the diamond distance from the phases of an eigenvalue list. |

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. The batch functions and the kernel switches exist in the Rust crate only; the C library does not export them.

## Functions that cannot be called this way

These functions of the C header have no C# method. The assembly decodes the status itself, so a status number never reaches you.

| C function | Reason |
| --- | --- |
| `rm_unitary_error_kind` | The assembly calls it inside and turns the status into `UnitaryErrorKind`. |
| `rm_unitary_error_kind_name` | The enum has the names, so no text lookup by number is needed. |

The function `rm_unitary_version` is `UnitaryLibrary.Version()`.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **Unreleased:** the first C# and .NET assembly. It has every function of the C library, in `double` and `float`, and errors as `UnitaryException`. It is not published to a package index yet.

The C# source is at [github.com/ricemath/ricemath-unitary/tree/main/csharp](https://github.com/ricemath/ricemath-unitary/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
