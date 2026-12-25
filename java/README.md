# ricemath-unitary for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

The library builds quantum gates, compares them and splits them into simple parts.
A gate is a table of numbers (a matrix), and a program must often build, compare or take apart such tables.
This package does that work for gates on one quantum bit (a qubit) and on two qubits.
It gives each function in `double` and in `float`.
It calls the native C library of ricemath-unitary with the Foreign Function and Memory API of Java.
It uses no JNI and no other package.

Source: [ricemath-unitary on GitHub](https://github.com/ricemath/ricemath-unitary/tree/main/java).

## Install

You need Java 22 or later and the native library `libricemath_unitary_capi` (the file name is `ricemath_unitary_capi.dll` on Windows and `libricemath_unitary_capi.dylib` on macOS).

Until then, build it from the source. The package is not on Maven Central yet.

1. Build the native library once: `cargo build --release -p ricemath-unitary-capi`.
2. Compile the package: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-unitary.jar -C classes .`.
4. Tell the package where the native file is. The package looks in this order:
   1. the file named by the system property `ricemath.unitary.lib`,
   2. the file named by the environment variable `RICEMATH_UNITARY_LIB`,
   3. a library packed in the jar (in `native/<os>-<arch>/`),
   4. the system library path.
5. Run your program with `java --enable-native-access=ALL-UNNAMED -Dricemath.unitary.lib=/path/to/libricemath_unitary_capi.so -cp ricemath-unitary.jar:yourclasses YourMain`.

When no place works, the error message names the property `ricemath.unitary.lib` and the expected file name.

## Maven and Gradle

The jar is to hold the native library for each platform. You install no C library.
When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-unitary</artifactId>
  <version>0.1.2</version>
</dependency>
```

```text
implementation("com.ricemath:ricemath-unitary:0.1.2")
```

Platforms in the jar (folder `native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64.
On another platform the error names the platform and the property `ricemath.unitary.lib`.
Run with `--enable-native-access=ALL-UNNAMED`.

## Example

The example builds a CNOT-like gate, finds its Weyl coordinates, counts the CNOT gates it needs, checks a one-qubit gate and then shows an error.

```java

import com.ricemath.unitary.Unitary;
import com.ricemath.unitary.UnitaryException;

/** The example of java/README.md. The gate compares its output with the page. */
public final class Example {
  private Example() {}

  public static void main(String[] args) {
    Unitary.Mat4 gate = Unitary.canonicalGate(Math.PI / 4, 0.0, 0.0);
    double[] weyl = Unitary.weylCoordinates(gate);
    System.out.printf("Weyl coordinates: %.6f %.6f %.6f%n", weyl[0], weyl[1] + 0.0, weyl[2] + 0.0);
    System.out.println("CNOT gates needed: " + Unitary.cnotCount(gate, 1e-9));
    double[] u = Unitary.rx(Math.PI / 2).data();
    System.out.printf("Defect of rx(pi/2): %.6f%n", Unitary.unitarityDefect(2, u));
    try {
      Unitary.rx(Double.NaN);
    } catch (UnitaryException e) {
      System.out.println("Error kind: " + e.kind());
      System.out.println("Field: " + e.field());
      System.out.println("Reason: " + e.reason());
    }
  }
}
```

<!-- expected output of java/examples/Example.java -->

```text
Weyl coordinates: 0.785398 0.000000 0.000000
CNOT gates needed: 1
Defect of rx(pi/2): 0.000000
Error kind: INVALID_INPUT
Field: theta
Reason: must be finite
```

## Numbers and matrices

- Angles and phases are in radians.
- A matrix is a `Mat2` (2 by 2) or a `Mat4` (4 by 4). Each holds `data()`, the real and imaginary part of every entry, row by row. `re(row, col)` and `im(row, col)` read one entry. The two-qubit basis order is `2 q0 + q1`.
- A function with the argument `d` takes flat row-by-row arrays of `d * d` complex numbers (`2*d*d` doubles), with `1 <= d <= 16`.
- A `float` call takes `float` arguments and gives `Mat2F`, `Mat4F` and the other records that end in `F`, or `float[]`.
- Results are `record` values. A result of three or four numbers is an array.
- No function takes a callback, so no exception has to cross a C callback.

## Errors

A call that the library rejects throws `UnitaryException`. It is an unchecked exception. The process does not stop.
The status number of the library never reaches you. You read the parts instead:

- `kind()`: an enum `UnitaryException.Kind`: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argumentIndex()`: the zero-based place of the bad argument, or -1.
- `field()`: the name of the bad field. `reason()`: a short text.
- `expected()`, `found()` and `index()`: counts, when the library sets them (`OptionalLong`).
- `expectedValue()` and `foundValue()`: numbers, when the library sets them (`OptionalDouble`).

A wrong array length in a `Mat2` or `Mat4` throws `IllegalArgumentException` before the call.

```java
try {
    Unitary.rx(Double.NaN);
} catch (UnitaryException e) {
    System.out.println(e.kind() + " " + e.field() + " " + e.reason());
}
```

```text
INVALID_INPUT theta must be finite
```

## Threads and memory

Every call uses its own confined arena, and no memory stays after the call.
The library keeps no state. You may call any method from many threads at once.

## Functions

Each function is a static method of `com.ricemath.unitary.Unitary` in lowerCamelCase. `rx(double)` and `rx(float)` are the two forms.


### `rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary.rx(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary.ry(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Unitary.rz(double theta)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `u3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `Unitary.u3(double theta, double phi, double lambda)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `double` | radian | A number. | Finite. |
  | `phi` | `double` | radian | A number. | Finite. |
  | `lambda` | `double` | radian | A number. | Finite. |

- **Result:** `Mat2`, a 2 by 2 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `canonicalGate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `Unitary.canonicalGate(double a, double b, double c)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `double` | radian | A number. | Finite. |
  | `b` | `double` | radian | A number. | Finite. |
  | `c` | `double` | radian | A number. | Finite. |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `Unitary.kron(Mat2 a, Mat2 b)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |
  | `b` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `zyzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Unitary.zyzAngles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `theta`, `phi`, `lambda` and `phase`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `u3Angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `Unitary.u3Angles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `theta`, `phi`, `lambda` and `phase`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `zxzAngles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Unitary.zxzAngles(Mat2 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat2` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `EulerAngles` with `theta`, `phi`, `lambda` and `phase`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `magicBasis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `Unitary.magicBasis(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `fromMagicBasis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `Unitary.fromMagicBasis(Mat4 y)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `Mat4`, a 4 by 4 matrix.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `symmetricUnitaryEigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `Unitary.symmetricUnitaryEigen(Mat4 m)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `SymmetricEigen` with `phases` (4) and `o` (16 numbers, row by row).

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `weylChamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `Unitary.weylChamber(double[] phases)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `double[]` | radian | Four phases. | Length 4, finite. |

- **Result:** `ChamberReduction` with `theta`, `raw`, `c` (the three Weyl coordinates) and `moves`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `weylCoordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `Unitary.weylCoordinates(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `makhlinInvariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `Unitary.makhlinInvariants(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `makhlinFromWeyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `Unitary.makhlinFromWeyl(double[] c)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `double[]` | radian | Three coordinates. | Length 3, finite. |

- **Result:** `double[]` of 3 numbers.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `kakDecompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `Unitary.kakDecompose(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `KakDecomposition` with `phase`, `a0`, `a1`, `c`, `b0` and `b1`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `kronFactor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `Unitary.kronFactor(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `LocalFactors` with `phase`, `a` and `b`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `unitarityDefect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `Unitary.unitarityDefect(int d, double[] u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `traceOverlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `Unitary.traceOverlap(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** `Complex` with `re` and `im`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `processFidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `Unitary.processFidelity(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `averageGateFidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `Unitary.averageGateFidelity(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `averageGateInfidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `Unitary.averageGateInfidelity(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `frobeniusDistance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `Unitary.frobeniusDistance(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `phaseInvariantDistance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `Unitary.phaseInvariantDistance(int d, double[] u, double[] v)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The size of the matrices. | 1 to 16. |
  | `u` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |
  | `v` | `double[]` | none | A d by d matrix, row by row, as real and imaginary parts (2*d*d numbers). | Length 2*d*d. |

- **Result:** a `double`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

### `specialUnitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `Unitary.specialUnitary(Mat4 u)`. The `float` form takes `float` arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Mat4` | none | The matrix. A `Mat` holds real and imaginary part of each entry, row by row. | A unitary matrix (each defect at most 2^-10). |

- **Result:** `SpecialUnitary` with `x` and `g`.

- **Errors:** `UnitaryException` with the kind `INVALID_INPUT` when an input is not finite or not a valid gate. Some functions throw `NO_VALUE` when the input has no answer.

## More functions

These functions of the C library are in the Java package too. Each has a `double` form and a `float` form.

| Method | Inputs | Result | What it does |
| --- | --- | --- | --- |
| `xyxAngles` | `Mat2 u` | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` | Finds the X-Y-X Euler angles of a one-qubit gate. |
| `xzxAngles` | `Mat2 u` | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` | Finds the X-Z-X Euler angles of a one-qubit gate. |
| `yzyAngles` | `Mat2 u` | `EulerAngles` with `theta`, `phi`, `lambda` and `phase` | Finds the Y-Z-Y Euler angles of a one-qubit gate. |
| `zsxAngles` | `Mat2 u` | `double[]` of 4 numbers | Finds the four angles of the Z and square-root-of-X form of a one-qubit gate. |
| `psxAngles` | `Mat2 u` | `double[]` of 4 numbers | Finds the four angles of the phase and square-root-of-X form of a one-qubit gate. |
| `rxx` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about X on both qubits. |
| `ryy` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Y on both qubits. |
| `rzz` | `double theta` | `Mat4`, a 4 by 4 matrix | Builds the two-qubit gate that turns about Z on both qubits. |
| `cphase` | `double phi` | `Mat4`, a 4 by 4 matrix | Builds the controlled-phase gate. |
| `fsim` | `double theta, double phi` | `Mat4`, a 4 by 4 matrix | Builds the fSim gate. |
| `controlled` | `Mat2 u` | `Mat4`, a 4 by 4 matrix | Builds the controlled version of a one-qubit gate. |
| `entanglingPowerFromWeyl` | `double[] c` | a `double` | Finds the entangling power from Weyl coordinates. |
| `entanglingPower` | `Mat4 u` | a `double` | Finds the entangling power of a two-qubit gate. |
| `locallyEquivalent` | `Mat4 u, Mat4 v, double tol` | a `boolean` | Tells whether two two-qubit gates differ only by one-qubit gates. |
| `operatorSchmidtFromWeyl` | `double[] c` | `double[]` of 4 numbers | Finds the four operator Schmidt coefficients from Weyl coordinates. |
| `operatorEntanglementFromWeyl` | `double[] c` | a `double` | Finds the operator entanglement from Weyl coordinates. |
| `operatorEntanglement` | `Mat4 u` | a `double` | Finds the operator entanglement of a two-qubit gate. |
| `diamondDistanceOneQubit` | `Mat2 u, Mat2 v` | a `double` | Finds the diamond distance of two one-qubit gates. |
| `canonicalOverlap` | `double[] c, double[] e` | `Complex` with `re` and `im` | Finds the overlap of two canonical gates. |
| `canonicalProcessFidelity` | `double[] c, double[] e` | a `double` | Finds the process fidelity of two canonical gates. |
| `canonicalAverageGateInfidelity` | `double[] c, double[] e` | a `double` | Finds the average gate infidelity of two canonical gates. |
| `threeCnotAngles` | `double[] c` | `double[]` of 3 numbers | Finds the three angles of the three-CNOT circuit of a gate. |
| `threeCnotCircuit` | `double[] angles` | `Mat4`, a 4 by 4 matrix | Builds the gate of the three-CNOT circuit from its angles. |
| `synthesize` | `Mat4 u` | `Mat4`, a 4 by 4 matrix | Rebuilds a two-qubit gate from its KAK parts. |
| `mirrorWeylCoordinates` | `Mat4 u` | `double[]` of 3 numbers | Finds the Weyl coordinates of a gate followed by SWAP. |
| `mirrorFromWeyl` | `double[] c` | `double[]` of 3 numbers | Finds the mirror Weyl coordinates from Weyl coordinates. |
| `cnotCountFromWeyl` | `double[] c, double tol` | an `int` | Finds the least number of CNOT gates from Weyl coordinates. |
| `cnotCount` | `Mat4 u, double tol` | an `int` | Finds the least number of CNOT gates for a two-qubit gate. |
| `isPerfectEntangler` | `double[] c` | a `boolean` | Tells whether Weyl coordinates belong to a perfect entangler. |
| `diamondDistanceFromPhases` | `double[] phases` | a `double` | Finds the diamond distance from the phases of an eigenvalue list. |

Not in this language: force_scalar_kernel, batch_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch. The batch functions and the kernel switches exist in the Rust crate only; the C library does not export them.

## Functions that cannot be called this way

These functions of the C header have no Java method. Java decodes the status itself, so a status number never reaches you.

| C function | Reason |
| --- | --- |
| `rm_unitary_error_kind` | The package calls it inside and turns the status into `UnitaryException.Kind`. |
| `rm_unitary_error_kind_name` | The enum has the names, so no text lookup by number is needed. |

The function `rm_unitary_version` is `Unitary.version()`.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **Unreleased:** the first Java package. It has every function of the C library, in `double` and `float`, and errors as `UnitaryException`. It is not published to a package index yet.

The Java source is at [github.com/ricemath/ricemath-unitary/tree/main/java](https://github.com/ricemath/ricemath-unitary/tree/main/java).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
