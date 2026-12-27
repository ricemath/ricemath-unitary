# ricemath-unitary

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

Every function of the library, in plain words, with its inputs, its result and the cases where it fails.

## In plain words

This library works with the gates of a <abbr title="A computer that stores information in qubits and changes it with gates, instead of with bits and logic switches.">quantum computer</abbr>. It builds a gate, compares two gates, and splits a hard two-qubit gate into simple one-qubit parts.

A [quantum logic gate](https://en.wikipedia.org/wiki/Quantum_logic_gate) is one step of a quantum program. It acts on [qubits](https://en.wikipedia.org/wiki/Qubit), and a computer stores it as a [unitary matrix](https://en.wikipedia.org/wiki/Unitary_matrix): a square table of [complex numbers](https://en.wikipedia.org/wiki/Complex_number). This library handles gates on one qubit (a 2 by 2 table) and on two qubits (a 4 by 4 table). The fidelity and distance functions also take tables of side 1 to 16.

**What you can do with it:**

- Build the usual one-qubit gates from an angle: [rx](#rx), [ry](#ry), [rz](#rz) and [u3](#u3).
- Build a two-qubit gate from simple parts: [kron](#kron) puts two one-qubit gates side by side, and [canonical_gate](#canonical_gate) builds the core entangling part.
- Score a real gate against the wanted gate with a number from 0 to 1: [process_fidelity](#process_fidelity) and [average_gate_fidelity](#average_gate_fidelity). Use [average_gate_infidelity](#average_gate_infidelity) when the error is small.
- Measure the distance between two gates: [frobenius_distance](#frobenius_distance), or [phase_invariant_distance](#phase_invariant_distance) when a global phase does not matter.
- Check that a table is a valid gate with [unitarity_defect](#unitarity_defect).
- Turn a one-qubit gate into angles for a machine that accepts only some turns: [zyz_angles](#zyz_angles), [zxz_angles](#zxz_angles) and [u3_angles](#u3_angles).
- Split any two-qubit gate into one-qubit gates around one core part with [kak_decompose](#kak_decompose). Find out how much a gate [entangles](https://en.wikipedia.org/wiki/Quantum_entanglement) the qubits with [weyl_coordinates](#weyl_coordinates).
- Test if two two-qubit gates are the same kind of gate with [makhlin_invariants](#makhlin_invariants).

**Who uses it:**

- Engineers who write the control software of a quantum computer. They turn a wanted gate into the turns that the hardware can do.
- Authors of a [compiler](https://en.wikipedia.org/wiki/Compiler) for quantum programs. They rewrite a two-qubit gate with as few two-qubit steps as possible.
- Physicists who test quantum hardware. They compare the gate that a machine did with the gate that they asked for.
- Students who learn how a two-qubit gate is built from simple parts.

**Main topics:**

- [Quantum logic gates](https://en.wikipedia.org/wiki/Quantum_logic_gate): the tables of numbers that the library builds and checks.
- [Rotations on the Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere): one-qubit gates are turns of a ball. [rx](#rx), [ry](#ry) and [rz](#rz) turn it about one axis.
- [Euler angles](https://en.wikipedia.org/wiki/Euler_angles): three turns in a row make any one-qubit gate. [zyz_angles](#zyz_angles) finds them.
- [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states): a score from 0 to 1 for how well two gates agree.
- [Matrix norms](https://en.wikipedia.org/wiki/Matrix_norm): the size of the difference between two gates, as a distance.
- [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition): the split of a two-qubit gate into one-qubit gates around a core part.
- <abbr title="A small region of three numbers (c0, c1, c2). Each two-qubit gate has one point in it, and two gates that differ only by one-qubit gates have the same point.">Weyl chamber</abbr> and <abbr title="Three numbers that stay the same when you change the one-qubit gates around a two-qubit gate.">Makhlin invariants</abbr>: three numbers that tell the kind of a two-qubit gate and how much it [entangles](https://en.wikipedia.org/wiki/Quantum_entanglement) the qubits.

**A small example.** The gates X and Z are very different. The test in the repository shows it. [process_fidelity](#process_fidelity) of X and Z is 0, [average_gate_fidelity](#average_gate_fidelity) is 1/3, and [average_gate_infidelity](#average_gate_infidelity) is 2/3. A gate that is compared with itself gives fidelity 1. The Rust code looks like this:

```rust
use ricemath_unitary::{process_fidelity, average_gate_fidelity, Complex};
let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
let f = process_fidelity(2, &x, &z).unwrap();        // 0
let g = average_gate_fidelity(2, &x, &z).unwrap();   // 1/3
```

Another real result: [weyl_coordinates](#weyl_coordinates) of the identity gate gives (0, 0, 0), and [makhlin_invariants](#makhlin_invariants) of it gives (1, 0, 3).

## Words to know

- **[Qubit](https://en.wikipedia.org/wiki/Qubit):** the smallest piece of quantum information. It is the quantum form of a bit.
- **[Gate](https://en.wikipedia.org/wiki/Quantum_logic_gate):** one step of a quantum program. It is a table of numbers (a matrix).
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)):** a square table of numbers. A one-qubit gate is 2 by 2. A two-qubit gate is 4 by 4.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with two parts, a real part and an imaginary part.
- **[Unitary](https://en.wikipedia.org/wiki/Unitary_matrix):** a matrix that is a valid gate. It keeps lengths the same. The library accepts a small error: each part of the check value must be at most 2^-10 (about 0.001).
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit for an angle. A half turn is pi radians (about 3.14159).
- **[Global phase](https://en.wikipedia.org/wiki/Phase_factor):** an angle that turns the whole gate. It has no effect on what you measure.
- **[Euler angles](https://en.wikipedia.org/wiki/Euler_angles):** three angles that build any one-qubit gate from simple turns, as in "turn about Z, then Y, then Z".
- **[Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states):** a score from 0 to 1 that tells how much two gates agree. 1 means the gates are the same.
- **Infidelity:** 1 minus the fidelity. It is the size of the error.
- **Weyl chamber:** a small region of space. Each two-qubit gate has a point in it that tells how much the gate entangles the qubits. (No good Wikipedia article covers this meaning. The article "Weyl chamber" is about a related idea in Lie theory.)
- **[Entangle](https://en.wikipedia.org/wiki/Quantum_entanglement):** link two qubits so that you cannot describe them one by one.
- **[KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition):** the split of a two-qubit gate into one-qubit gates, one core part and a global phase.
- **Makhlin invariants:** three numbers that stay the same when you change the one-qubit gates around a two-qubit gate.
- **[Magic basis](https://en.wikipedia.org/wiki/Bell_state):** a special way to write a two-qubit gate. Its four columns are the Bell states with some phases. It makes some work easier.
- **[Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product):** the way to put two one-qubit gates side by side to make one two-qubit gate.
- **[Row-major](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** a way to store a matrix in one list. The list holds the first row, then the second row, and so on.
- **[Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere):** a ball whose points are the states of one qubit. A one-qubit gate turns the ball.
- **[Determinant](https://en.wikipedia.org/wiki/Determinant):** one number that a square matrix gives. For a gate it is a point on the unit circle, and its angle is tied to the global phase.
- **[Trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)):** the sum of the numbers on the diagonal of a matrix.
- **[Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices):** the three 2 by 2 matrices X, Y and Z. A turn about an axis is built from them.
- **[CNOT](https://en.wikipedia.org/wiki/Controlled_NOT_gate):** a two-qubit gate that flips the second qubit when the first qubit is 1. It entangles the qubits.

## How the parts fit together

The functions form six groups. Each group has its own use, and the list says which function feeds which.

![A map of the five function groups and which one feeds which.](../images/parts-map.svg)

- **Build gates** ([rx](#rx), [ry](#ry), [rz](#rz), [u3](#u3), [canonical_gate](#canonical_gate), [kron](#kron)): make test gates or put a decomposition back together. [u3_angles](#u3_angles) is the inverse of [u3](#u3). [kron_factor](#kron_factor) is the inverse of [kron](#kron).
- **Check and compare gates** ([unitarity_defect](#unitarity_defect), [trace_overlap](#trace_overlap), [process_fidelity](#process_fidelity), [average_gate_fidelity](#average_gate_fidelity), [average_gate_infidelity](#average_gate_infidelity), [frobenius_distance](#frobenius_distance), [phase_invariant_distance](#phase_invariant_distance)): call [unitarity_defect](#unitarity_defect) first if you doubt a matrix. [trace_overlap](#trace_overlap) is the base of the scores. Use a fidelity for a score, or a distance for a gap. Use [phase_invariant_distance](#phase_invariant_distance) instead of [frobenius_distance](#frobenius_distance) when a global phase does not matter. Use [average_gate_infidelity](#average_gate_infidelity) instead of [average_gate_fidelity](#average_gate_fidelity) for small errors.
- **Euler angles of a one-qubit gate** ([zyz_angles](#zyz_angles), [zxz_angles](#zxz_angles), [u3_angles](#u3_angles)): pick the one that matches the turns of your machine.
- **Two-qubit gates** ([weyl_coordinates](#weyl_coordinates), [makhlin_invariants](#makhlin_invariants), [kak_decompose](#kak_decompose), [kron_factor](#kron_factor)): [weyl_coordinates](#weyl_coordinates) and [makhlin_invariants](#makhlin_invariants) tell the kind of a gate. [kak_decompose](#kak_decompose) also gives the one-qubit gates. [kron_factor](#kron_factor) works only when the gate does not entangle. [makhlin_from_weyl](#makhlin_from_weyl) and [weyl_chamber](#weyl_chamber) are for the case that you already have coordinates or phases.
- **Change the form of a gate** ([special_unitary](#special_unitary), [magic_basis](#magic_basis), [from_magic_basis](#from_magic_basis), [symmetric_unitary_eigen](#symmetric_unitary_eigen)): these are the inner steps of the two-qubit functions. You seldom call them yourself.
- **Batch functions** ([frobenius_distance_batch](#frobenius_distance_batch), [trace_overlap_batch](#trace_overlap_batch), [kron_batch](#kron_batch)): the same work for many inputs in one call (Rust only).

The two-qubit work follows this path. [weyl_coordinates](#weyl_coordinates) does steps 1 to 4 for you.

1. [special_unitary](#special_unitary) removes the global phase.
2. [magic_basis](#magic_basis) changes the basis.
3. [symmetric_unitary_eigen](#symmetric_unitary_eigen) finds four phases.
4. [weyl_chamber](#weyl_chamber) folds the phases into three coordinates.
5. [kak_decompose](#kak_decompose) then solves for the one-qubit gates with [kron_factor](#kron_factor).

![Three coordinates c0, c1 and c2 place a two-qubit gate in a small region called the Weyl chamber. Corners: the identity, CNOT and SWAP. Illustration, not to scale.](../images/weyl-chamber.svg)

![One-qubit gate as three turns in a row: first a turn about Z by lambda, then about Y by theta, then about Z by phi, and a global phase.](../images/euler-zyz.svg)

![A two-qubit gate as one-qubit gates on each wire, then the core gate, then more one-qubit gates, with a global phase. This is the KAK decomposition.](../images/kak-circuit.svg)

## Build gates

### rx

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number (not NaN, not infinite).

**Result:** A 2 by 2 unitary matrix.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

**More detail:** The result is the turn of one qubit about the X axis of the [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere). The matrix is [[c, -i s], [-i s, c]] with c = cos(theta/2) and s = sin(theta/2). The angle is halved, so a turn by pi gives -i times the [Pauli matrix](https://en.wikipedia.org/wiki/Pauli_matrices) X, and not X itself. Any finite angle works, with no limit on its range. The angle is in radians, not in degrees.

**How it fits:** Use [ry](#ry) and [rz](#rz) for the other two axes. Use [u3](#u3) for a general gate in one call. [zxz_angles](#zxz_angles) gives angles that use this gate as the middle turn.

Sources: derived in this repository. Method: docs/methods/gates.md#rx.

### ry

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number.

**Result:** A 2 by 2 unitary matrix with real entries.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

**More detail:** The result is the turn of one qubit about the Y axis of the [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere). The matrix is [[c, -s], [s, c]] with c = cos(theta/2) and s = sin(theta/2), so all its entries are real. The angle is halved, as for [rx](#rx). Any finite angle works, in radians.

**How it fits:** Use [rx](#rx) and [rz](#rz) for the other two axes. Use [u3](#u3) when you also need the outer phases. [zyz_angles](#zyz_angles) gives angles that use this gate as the middle turn.

Sources: derived in this repository. Method: docs/methods/gates.md#ry.

### rz

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number.

**Result:** A 2 by 2 unitary matrix. Only its diagonal has values.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

**More detail:** The result is the turn of one qubit about the Z axis of the [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere). The matrix is diagonal: diag(e^(-i theta/2), e^(i theta/2)). The angle is halved, so a turn by pi gives -i times the [Pauli matrix](https://en.wikipedia.org/wiki/Pauli_matrices) Z, and not Z itself. Any finite angle works, in radians.

**How it fits:** Use [rx](#rx) and [ry](#ry) for the other two axes. [u3](#u3) is two of these turns around a Y turn, with a global phase. [zyz_angles](#zyz_angles) finds the angles of such a chain.

Sources: derived in this repository. Method: docs/methods/gates.md#rz.

### u3

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

**Inputs:**
- `theta` in radians, any finite number. It sets how far the gate turns.
- `phi` in radians, any finite number. It is the angle of the first phase.
- `lambda` in radians, any finite number. It is the angle of the second phase.

**Result:** A 2 by 2 unitary matrix.

**It fails when:** one of the three angles is NaN or infinite.

**Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

**More detail:** The result is the matrix [[c, -e^(i lambda) s], [e^(i phi) s, e^(i (phi + lambda)) c]] with c = cos(theta/2) and s = sin(theta/2). It equals e^(i (phi + lambda)/2) times Rz(phi), Ry(theta) and Rz(lambda) in a row, so it is a chain of three [Euler](https://en.wikipedia.org/wiki/Euler_angles) turns with a [global phase](https://en.wikipedia.org/wiki/Phase_factor). The test in the library shows that u3(pi/2, 0, pi) is the Hadamard gate. Do not drop the phase factor when you compare matrices. All angles are in radians and any finite value works.

**How it fits:** [u3_angles](#u3_angles) is the inverse: it gives the three angles for a matrix. Use [ry](#ry) when you need a lone Y turn.

Sources: derived in this repository. Method: docs/methods/gates.md#u3.

### canonical_gate

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

**Inputs:**
- `a` in radians, any finite number. It is the strength of the XX interaction.
- `b` in radians, any finite number. It is the strength of the YY interaction.
- `c` in radians, any finite number. It is the strength of the ZZ interaction.

**Result:** A 4 by 4 unitary matrix.

**It fails when:** one of the three numbers is NaN or infinite.

**Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

**More detail:** The result is exp(i (a XX + b YY + c ZZ)). XX, YY and ZZ are the [Kronecker products](https://en.wikipedia.org/wiki/Kronecker_product) of two equal [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices), so each of a, b and c is the strength of one two-qubit interaction. This is the core part of a [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition): every two-qubit gate is this gate with one-qubit gates around it. The exponent has a plus sign and no factor 1/2, which differs from [rx](#rx). With a = b = c = pi/4 the result is a SWAP gate times a global phase, as a test in the library shows. Any finite values work, also values outside the Weyl chamber.

**How it fits:** [kak_decompose](#kak_decompose) splits a gate into this core part and one-qubit gates, and [weyl_coordinates](#weyl_coordinates) gives its three numbers. Use [kron](#kron) to put one-qubit gates around it.

Sources: derived in this repository. Method: docs/methods/gates.md#canonical_gate.

### kron

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

**Inputs:**
- `a`: a 2 by 2 matrix. It acts on the first qubit. Each entry must be finite.
- `b`: a 2 by 2 matrix. It acts on the second qubit. Each entry must be finite.

**Result:** A 4 by 4 matrix, the Kronecker product of `a` and `b`.

**It fails when:** an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary.

**Method:** It multiplies each entry of `a` by the whole matrix `b`.

**More detail:** The [Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product) of two 2 by 2 matrices is a 4 by 4 matrix with entry [2p + r][2q + s] equal to a[p][q] times b[r][s]. The first matrix `a` acts on the first qubit, the one that counts as most significant. If you swap `a` and `b`, the gates act on the other qubits. A test in the library shows that kron(X, I) sends the state |00> to |10>. The function does not require unitary input, so it also works for other 2 by 2 matrices.

**How it fits:** [kron_factor](#kron_factor) is the inverse for a gate that does not entangle. [canonical_gate](#canonical_gate) builds the part that does entangle. [kron_batch](#kron_batch) does many pairs in one call.

Sources: a definition. Method: docs/methods/gates.md#kron.

## Change the form of a gate

### special_unitary

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge.

**Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

**More detail:** Every 4 by 4 unitary matrix u can be written as e^(i g) times a matrix x with [determinant](https://en.wikipedia.org/wiki/Determinant) 1. This function returns x and g. It first replaces u by its nearest unitary matrix, the unitary factor of the [polar decomposition](https://en.wikipedia.org/wiki/Polar_decomposition), and then takes g from the angle of the determinant divided by 4. The angle g lies between -pi/4 and pi/4, so a phase that you added outside this range does not come back. The test in the library shows that i times the identity gives g = 0 and x = i times the identity, because its determinant is already 1.

**How it fits:** [magic_basis](#magic_basis) is the usual next step. [weyl_coordinates](#weyl_coordinates) and [kak_decompose](#kak_decompose) call this function. [unitarity_defect](#unitarity_defect) tells how far a matrix is from unitary.

Sources: Higham, N. J. (2008). Method: docs/methods/special.md#special_unitary.

### magic_basis

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. It does not need to be unitary.

**Result:** A 4 by 4 matrix, the same gate in the magic basis.

**It fails when:** an entry of `u` is NaN or infinite.

**Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

**More detail:** The magic basis is a set of four two-qubit states: the [Bell states](https://en.wikipedia.org/wiki/Bell_state) with some phases. In this basis a product of two one-qubit gates with determinant 1 becomes a real orthogonal matrix, and a canonical gate becomes a diagonal matrix. That makes the two-qubit gate class easy to read. The result is Q-dagger times u times Q, where Q holds the four basis states as columns. This function does not remove the global phase, and it does not check that u is unitary.

**How it fits:** Call [special_unitary](#special_unitary) first if you need determinant 1. [from_magic_basis](#from_magic_basis) undoes this step. [symmetric_unitary_eigen](#symmetric_unitary_eigen) works on the product of the result with its transpose.

Sources: a definition. Method: docs/methods/special.md#magic_basis.

### from_magic_basis

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

**Inputs:** `y`: a 4 by 4 matrix in the magic basis. Each entry must be finite.

**Result:** A 4 by 4 matrix in the usual basis.

**It fails when:** an entry of `y` is NaN or infinite.

**Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

**More detail:** This is the inverse of [magic_basis](#magic_basis). It takes a matrix y in the magic basis and returns Q times y times Q-dagger, where Q holds the four magic basis states as columns. Round trips lose only rounding errors. The function does not check that y is unitary.

**How it fits:** Use it after work that you did in the magic basis, for example to turn the result of a decomposition back into a gate. [kak_decompose](#kak_decompose) uses it to build the one-qubit gates.

Sources: a definition. Method: docs/methods/special.md#from_magic_basis.

### symmetric_unitary_eigen

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

**Inputs:** `m`: a 4 by 4 matrix. It must be unitary within 2^-10. It must also be symmetric: each pair of mirror entries must differ by at most 2^-10.

**Result:** Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10.

**Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

**More detail:** A matrix m that is unitary and symmetric (m equals its transpose, which is not the same as Hermitian) can be written as m = O diag(e^(i phase)) O^T with a real [orthogonal matrix](https://en.wikipedia.org/wiki/Orthogonal_matrix) O. The function returns the four phases, smallest first, and O with determinant 1. The real part and the imaginary part of m commute, so one real turn makes both [diagonal](https://en.wikipedia.org/wiki/Diagonal_matrix). The method is the [Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm) on both parts together. It stops when the off-diagonal part is at most 8 machine epsilons of the size of the matrix, after at most 32 sweeps. If two phases are equal, the matching columns of O are not unique, so do not compare them.

**How it fits:** Feed it the matrix y^T y, where y comes from [magic_basis](#magic_basis). Pass the phases to [weyl_chamber](#weyl_chamber). [weyl_coordinates](#weyl_coordinates) does all these steps for a gate.

Sources: Cardoso, J.-F.; Souloumiac, A. (1996). Method: docs/methods/symunitary.md#symmetric_unitary_eigen.

## Check and compare gates

### unitarity_defect

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

**Inputs:**
- `d`: the side of the matrix, from 1 to 16. It is not the number of qubits.
- `u`: a list of d times d complex numbers, row-major. Each entry must be finite.

**Result:** A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.

**It fails when:** `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite.

**Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

**More detail:** A matrix U is unitary when U-dagger times U is the identity. This function takes the matrix U-dagger U minus the identity and returns the largest real or imaginary part of its entries, in size. It is 0 for an exact gate. The other functions of the library accept a matrix when this number is at most 2^-10. The test in the library shows that the 2 by 2 matrix with rows (0.5, 0) and (0, 1) has defect 0.75. The number is not a matrix norm: it is one single part of one entry.

**How it fits:** Call it before other functions when you doubt a matrix. [trace_overlap](#trace_overlap) compares two matrices that pass this test. [special_unitary](#special_unitary) can clean a matrix that is nearly unitary.

Sources: a definition. Method: docs/methods/overlap.md#unitarity_defect.

### trace_overlap

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10.
- `v`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10.

**Result:** A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It sums the diagonal of (U-dagger times V).

**More detail:** The overlap of two gates U and V is the [trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)) of U-dagger times V, that is, the sum of conj(u_ij) times v_ij over all entries. It is a complex number. Its size is between 0 and d, and it is d exactly when the gates are the same up to a global phase. The angle of the number is that phase. All fidelities and distances of the library are built from it.

**How it fits:** [process_fidelity](#process_fidelity) squares its size. [phase_invariant_distance](#phase_invariant_distance) uses its size. [trace_overlap_batch](#trace_overlap_batch) does many pairs in one call.

Sources: a definition. Method: docs/methods/overlap.md#trace_overlap.

### process_fidelity

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It squares the size of the trace overlap and divides by d squared.

**More detail:** The process fidelity of two gates is the square of the size of their [trace overlap](#trace_overlap) divided by d squared: |Tr(U-dagger V)|^2 / d^2. It is 1 when the gates are the same up to a global phase, and 0 when the trace overlap is 0. The test in the library shows that X and Z give 0. The value does not depend on the global phase of either gate. This is one form of [fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states) for gates.

**How it fits:** [average_gate_fidelity](#average_gate_fidelity) and [average_gate_infidelity](#average_gate_infidelity) are computed from this number. Use [phase_invariant_distance](#phase_invariant_distance) when you want a distance and not a score.

Sources: a definition. Method: docs/methods/fidelity.md#process_fidelity.

### average_gate_fidelity

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

**More detail:** This is the [fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states) that a gate has on average over all input states. It is (d F + 1) / (d + 1), where F is the [process fidelity](#process_fidelity). The lowest value is 1/(d + 1), for a process fidelity of 0: for one qubit (d = 2) this is 1/3. The test in the library shows that X against Z gives 1/3. Papers and machine reports often quote this score.

**How it fits:** It is built on [process_fidelity](#process_fidelity). Use [average_gate_infidelity](#average_gate_infidelity) when the gate is nearly perfect, because 1 minus a number near 1 loses digits.

Sources: Nielsen, M. A. (2002), Nielsen, M. A.; Chuang, I. L. (2000). Method: docs/methods/fidelity.md#average_gate_fidelity.

### average_gate_infidelity

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 0 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

**More detail:** The infidelity is 1 minus the [average gate fidelity](#average_gate_fidelity), and it equals d/(d + 1) times (1 minus the [process fidelity](#process_fidelity)). The function computes it directly, so it keeps its digits when the error is tiny. The test in the library shows that X against Z gives 2/3.

**How it fits:** It is the small-error partner of [average_gate_fidelity](#average_gate_fidelity). [process_fidelity](#process_fidelity) gives the plain score.

Sources: Nielsen, M. A. (2002), Nielsen, M. A.; Chuang, I. L. (2000). Method: docs/methods/fidelity.md#average_gate_infidelity.

### frobenius_distance

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 only when the matrices are equal.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

**More detail:** The distance is the square root of the sum of the squared sizes of the entries of U minus V. This is the [Frobenius norm](https://en.wikipedia.org/wiki/Matrix_norm#Frobenius_norm) of the difference of the matrices. It is 0 only for equal matrices. A global phase counts as a difference: the 1 by 1 matrices 1 and -1 are at distance 2, as a test in the library shows.

**How it fits:** Use [phase_invariant_distance](#phase_invariant_distance) when a global phase must not count. [trace_overlap](#trace_overlap) gives the phase difference. [frobenius_distance_batch](#frobenius_distance_batch) does many pairs in one call.

Sources: a definition. Method: docs/methods/distance.md#frobenius_distance.

### phase_invariant_distance

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

**More detail:** The distance is the square root of 2 times (d minus the size of the [trace overlap](#trace_overlap)). It equals the smallest [Frobenius distance](#frobenius_distance) that you can reach by turning the global phase of one gate. It is 0 when the gates are the same up to a global phase: the 1 by 1 matrices 1 and i give 0, as a test in the library shows. The formula is arranged to keep its digits when the answer is near 0.

**How it fits:** It is the distance partner of [frobenius_distance](#frobenius_distance) for the case that a global phase does not matter. [process_fidelity](#process_fidelity) is the score form.

Sources: derived in this repository. Method: docs/methods/distance.md#phase_invariant_distance.

## Euler angles of a one-qubit gate

### zyz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It removes the global phase with the determinant and reads the angles from the entries.

**More detail:** Any one-qubit gate u can be written as e^(i phase) times Rz(phi), Ry(theta) and Rz(lambda) in a row. The function returns these four numbers. It takes theta = 2 atan2(|u10|, |u00|), because the form 2 acos(|u00|) loses half of its digits near theta = 0. Then it removes the global phase with the [determinant](https://en.wikipedia.org/wiki/Determinant) and reads phi and lambda from the angles of the entries. The angle theta is in [0, pi]. The other three angles are in (-pi, pi]. If u10 is exactly 0, the function gives phi = lambda. If u11 is exactly 0, it gives lambda = -phi. The angles are called [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).

**How it fits:** [rz](#rz) and [ry](#ry) rebuild the gate from the angles; keep the phase. [u3_angles](#u3_angles) gives the same angles with a different phase. [zxz_angles](#zxz_angles) is the form with an X middle turn.

Sources: derived in this repository. Method: docs/methods/euler_zyz.md#zyz_angles.

### u3_angles

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

**More detail:** The function gives theta, phi and lambda such that u = e^(i phase) times u3(theta, phi, lambda). The three angles are the same as in [zyz_angles](#zyz_angles). Only the phase differs, because [u3](#u3) has its own phase factor e^(i (phi + lambda)/2). The function subtracts (phi + lambda)/2 from the ZYZ phase and wraps the result into (-pi, pi]. Keep the phase when you rebuild the gate.

**How it fits:** [u3](#u3) rebuilds the gate from the first three numbers. [zyz_angles](#zyz_angles) is the same split with the Z-Y-Z phase.

Sources: derived in this repository. Method: docs/methods/euler_zyz.md#u3_angles.

### zxz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians: `theta`, `phi`, `lambda` and `phase`.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

**More detail:** The function gives phi, theta, lambda and phase such that u = e^(i phase) times Rz(phi), Rx(theta) and Rz(lambda) in a row. The middle angle is theta = 2 atan2(|u10|, |u00|), in [0, pi]. The other angles are in (-pi, pi]. The method moves the gate by a fixed change of axes so that the Y turn of [zyz_angles](#zyz_angles) becomes an X turn. The input is not cleaned first. For an exactly diagonal gate the function gives phi = lambda, and the free angles can jump near the poles theta = 0 and theta = pi. These angles are [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).

**How it fits:** [rz](#rz) and [rx](#rx) rebuild the gate from the angles. [zyz_angles](#zyz_angles) is the form with a Y middle turn.

Sources: derived in this repository. Method: docs/methods/euler_zxz.md#zxz_angles.

## Two-qubit gates

### weyl_chamber

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

**Inputs:** `phases`: four angles in radians, in any order. Each must be finite. Half of their sum must be within 2^-10 of a multiple of pi.

**Result:** The three coordinates (largest first, each in radians), the steps of the move and some middle values.

**It fails when:** a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi.

**Method:** It applies a short list of steps that fold the point into the chamber.

**More detail:** A two-qubit gate with determinant 1 has four phases in the [magic basis](#magic_basis). The coordinates (c0, c1, c2) come from sums of pairs of these phases. Many triples give the same gate class, so the function folds the point into the Weyl chamber, where pi/4 is at least c0, c0 is at least c1, and c1 is at least the size of c2. The folding uses three kinds of steps: a shift by pi/2, a swap of two coordinates, and a sign flip of two coordinates. Each step is a gate identity with one-qubit gates, and the function returns the list of steps. Near the face c0 = pi/4, the value of c0 may be above pi/4 by at most 4096 machine epsilons.

**How it fits:** [symmetric_unitary_eigen](#symmetric_unitary_eigen) gives the phases. [weyl_coordinates](#weyl_coordinates) starts from a matrix and calls this function. [kak_decompose](#kak_decompose) uses the list of steps.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Tucci, R. R. (2005). Method: docs/methods/chamber.md#weyl_chamber.

### weyl_coordinates

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

**Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

**More detail:** The three numbers c0, c1 and c2 place the gate in the Weyl chamber. Two two-qubit gates have the same coordinates exactly when one is the other with one-qubit gates before and after. The identity gives (0, 0, 0), as a test in the library shows. A CNOT gate sits at (pi/4, 0, 0). The gate does not entangle the qubits when all three numbers are 0. The method is part of the [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition): remove the global phase, go to the magic basis, find the phases of its product with its transpose, and fold them.

**How it fits:** [kak_decompose](#kak_decompose) gives these numbers and the one-qubit gates. [makhlin_invariants](#makhlin_invariants) is another test for the same question. [canonical_gate](#canonical_gate) builds a gate from the numbers.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Tucci, R. R. (2005). Method: docs/methods/weyl.md#weyl_coordinates.

### makhlin_invariants

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

**More detail:** For a gate u, let m be the product of the transpose of its magic-basis matrix with that matrix. The first number is G1 = tr(m)^2 / (16 det u), a complex number. The second is G2 = real part of (tr(m)^2 - tr(m^2)) / (4 det u). The result lists the real part of G1, the imaginary part of G1 and G2. Two gates are equal up to one-qubit gates exactly when these numbers are equal. The identity gives (1, 0, 3), CNOT gives (0, 0, 1) and SWAP gives (-1, 0, -3). The function does not clean the matrix first.

**How it fits:** [makhlin_from_weyl](#makhlin_from_weyl) gives the same numbers from coordinates. [weyl_coordinates](#weyl_coordinates) answers the same question with three angles. Use [kak_decompose](#kak_decompose) when you also need the one-qubit gates.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Makhlin, Y. (2002). Method: docs/methods/invariants.md#makhlin_invariants.

### makhlin_from_weyl

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

**Inputs:** `c`: three numbers in radians. Each must be finite.

**Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2.

**It fails when:** one of the three numbers is NaN or infinite.

**Method:** It puts the coordinates in the closed formulas for G1 and G2.

**More detail:** The function puts the three coordinates into closed formulas for G1 and G2. It first forms four angles from sums of the coordinates, then sums their complex exponentials. For the matrix of canonical_gate(c0, c1, c2), [makhlin_invariants](#makhlin_invariants) gives the same values. The coordinates do not have to lie in the Weyl chamber. They are canonical angles, and not the half angles of [rx](#rx).

**How it fits:** Use it when you hold coordinates from [weyl_coordinates](#weyl_coordinates) and no matrix. [makhlin_invariants](#makhlin_invariants) takes the matrix instead.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Makhlin, Y. (2002). Method: docs/methods/invariants.md#makhlin_from_weyl.

### kak_decompose

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

**Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

**More detail:** The result writes the gate as e^(i phase) times kron(a0, a1), then the canonical gate with coordinates c, then kron(b0, b1). The four one-qubit gates have determinant 1. The phase is in (-pi, pi], and the coordinates are in the Weyl chamber. The method is the [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition), a form of the [Cartan decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition). The function works on the unitary factor of the matrix that you give.

**How it fits:** [kron](#kron) and [canonical_gate](#canonical_gate) put the parts back together. [weyl_coordinates](#weyl_coordinates) gives only the coordinates. [kron_factor](#kron_factor) does the last step for each side.

Sources: Tucci, R. R. (2005), Vatan, F.; Williams, C. (2004), Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003). Method: docs/methods/kak.md#kak_decompose.

### kron_factor

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10. It must be a product of two one-qubit gates.

**Result:** A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate).

**Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

**More detail:** For a gate that is a product of two one-qubit gates, the result is e^(i phase) times kron(a, b), with a and b of determinant 1. The sign of the pair is not fixed: (-a, -b) gives the same product. The function cleans the matrix, takes the blocks of the largest entry, and reads each factor from a block. If the product of the factors differs from the matrix by more than 2^-10 in any entry, the gate entangles the qubits and the function fails. A CNOT gate is an example.

**How it fits:** [kron](#kron) is the inverse. [kak_decompose](#kak_decompose) handles every two-qubit gate and calls this function. [weyl_coordinates](#weyl_coordinates) tells you first if the gate is a product: the three numbers are then 0.

Sources: derived in this repository. Method: docs/methods/local.md#kron_factor.

## Batch functions

These functions are in the Rust library only. Each one does the work of a single function for many inputs in one call. Each result has the same bits as the single function gives for that input.

### frobenius_distance_batch

**In plain words:** Measures the distance between many pairs of gates in one call. You need it when you compare a long list of gates with a list of target gates.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the distance, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

**More detail:** Lane k of the result is exactly the same as [frobenius_distance](#frobenius_distance) on the k-th pair, bit for bit, or the same error. The function cuts the list into chunks of at most 64 pairs. A bad pair gives an error in its own place and does not stop the others. It allocates no memory.

**How it fits:** It does the work of [frobenius_distance](#frobenius_distance) for many pairs. [batch_kernel](#batch_kernel) tells which code runs the chunks.

Sources: the same method as frobenius_distance.

### trace_overlap_batch

**In plain words:** Finds the overlap number of many pairs of gates in one call. You need it when you compare a long list of gates and want the phase too.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the overlap, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

**More detail:** Lane k of the result is exactly the same as [trace_overlap](#trace_overlap) on the k-th pair, bit for bit, or the same error. The function cuts the list into chunks of at most 64 pairs. A bad pair gives an error in its own place and does not stop the others. It allocates no memory.

**How it fits:** It does the work of [trace_overlap](#trace_overlap) for many pairs. [batch_kernel](#batch_kernel) tells which code runs the chunks.

Sources: the same method as trace_overlap.

### kron_batch

**In plain words:** Puts many pairs of one-qubit gates side by side in one call. You need it when you build a long list of two-qubit gates.

**Inputs:**
- `a` and `b`: the one-qubit gates. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the 4 by 4 gate, or the error of the single function for that pair.

**It fails when:** `a` or `b` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

**More detail:** Lane k of the result is exactly the same as [kron](#kron) on the k-th pair, bit for bit, or the same error. The function cuts the list into chunks of at most 64 pairs. A bad pair gives an error in its own place and does not stop the others. It allocates no memory.

**How it fits:** It does the work of [kron](#kron) for many pairs. [batch_kernel](#batch_kernel) tells which code runs the chunks.

Sources: the same method as kron.

### batch_kernel

**In plain words:** Tells you the name of the code that does the batch work. Today the name is "scalar". The name never changes the numbers.

**Result:** The text "scalar".

**More detail:** The batch functions run their chunks through one kernel, which is a piece of code. The name is "scalar" by default. With the feature `simd` it can also be "avx2" on a processor with AVX2, or "neon" on ARM64. The name never changes the numbers: every kernel gives the same bits as the single functions. Use the name to log or to test which kernel runs.

**How it fits:** It reports the kernel of [frobenius_distance_batch](#frobenius_distance_batch), [trace_overlap_batch](#trace_overlap_batch) and [kron_batch](#kron_batch). [force_scalar_kernel](#force_scalar_kernel) turns the plain kernel on.

Sources: a definition. Method: docs/methods/batch.md#batch_kernel.

### force_scalar_kernel

**In plain words:** Turns the scalar code on for the batch work, for tests. It never changes the numbers.

**Result:** Nothing. The call force_scalar_kernel(true) makes batch_kernel return "scalar".

**More detail:** This function exists only with the feature `simd`. With `true` it makes the batch functions use the plain scalar code, so you can compare it with the fast code in a test. With `false` it lets them choose again. The numbers do not change in either case.

**How it fits:** After the call with `true`, [batch_kernel](#batch_kernel) returns "scalar". The batch functions are [frobenius_distance_batch](#frobenius_distance_batch), [trace_overlap_batch](#trace_overlap_batch) and [kron_batch](#kron_batch).

Sources: a definition. Method: docs/methods/batch.md#force_scalar_kernel.

## More functions in the Fortran package

The Fortran package has 29 more routines of the C library. Each one is a call `rm_<name>`; the C name is `rm_unitary_<name>`. Each section has the plain words, the inputs with their units, the result and the cases where it fails. The example after the list is a real program with its real output.

### xyx_angles

**In plain words:** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. Use it when a machine can turn only about these axes.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: derived in this repository. Method: docs/methods/euler_zxz.md#xyx_angles.

### xzx_angles

**In plain words:** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: derived in this repository. Method: docs/methods/euler_zxz.md#xzx_angles.

### yzy_angles

**In plain words:** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: derived in this repository. Method: docs/methods/euler_zxz.md#yzy_angles.

### zsx_angles

**In plain words:** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. It gives the angles a2, a1, a0 and a global phase.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(sx_angles)`: `a2`, `a1`, `a0` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: Nielsen, M. A.; Chuang, I. L. (2000). Method: docs/methods/euler_zyz.md#zsx_angles.

### psx_angles

**In plain words:** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). It gives the angles a2, a1, a0 and a global phase.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(sx_angles)`: `a2`, `a1`, `a0` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: Nielsen, M. A.; Chuang, I. L. (2000). Method: docs/methods/euler_zyz.md#psx_angles.

### rxx

**In plain words:** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/gates.md#rxx.

### ryy

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/gates.md#ryy.

### rzz

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/gates.md#rzz.

### fsim

**In plain words:** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. Many superconducting machines run it.

**Inputs:** `theta` and `phi`, real, radians; both finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` or `phi` is NaN or infinite.

Sources: a definition. Method: docs/methods/gates.md#fsim.

### controlled

**In plain words:** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

Sources: a definition. Method: docs/methods/gates.md#controlled.

### entangling_power_from_weyl

**In plain words:** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out`, real, no unit; from 0 to 2/9.

**It fails when:** A coordinate is NaN or infinite.

Sources: Zanardi, P. (2001), Balakrishnan, S.; Sankaranarayanan, R. (2010). Method: docs/methods/invariants.md#entangling_power_from_weyl.

### entangling_power

**In plain words:** Tells how much a two-qubit gate entangles the qubits. It is 0 for a gate that makes no entanglement.

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out`, real, no unit; from 0 to 2/9.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

Sources: Zanardi, P. (2001), Balakrishnan, S.; Sankaranarayanan, R. (2010). Method: docs/methods/invariants.md#entangling_power.

### locally_equivalent

**In plain words:** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.

**Inputs:** `u(4,4)` and `v(4,4)` complex; `tol` real, no unit, not negative and finite.

**Result:** `out`, logical: true when the gates are of the same kind within `tol`.

**It fails when:** `u` or `v` is not a unitary 4 by 4 matrix, or `tol` is negative, NaN or infinite.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Makhlin, Y. (2002). Method: docs/methods/invariants.md#locally_equivalent.

### operator_schmidt_from_weyl

**In plain words:** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. They show how the gate splits into one-qubit parts.

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out(4)`, real, no unit; the weights, which add up to 1.

**It fails when:** A coordinate is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/local.md#operator_schmidt_from_weyl.

### operator_entanglement_from_weyl

**In plain words:** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. It is 0 for a gate of two one-qubit gates.

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out`, real, no unit.

**It fails when:** A coordinate is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/local.md#operator_entanglement_from_weyl.

### operator_entanglement

**In plain words:** Gives the operator entanglement of a two-qubit gate. It is 0 for a gate of two one-qubit gates.

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out`, real, no unit.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

Sources: derived in this repository. Method: docs/methods/local.md#operator_entanglement.

### diamond_distance_one_qubit

**In plain words:** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. Use it for a worst-case error.

**Inputs:** `u(2,2)` and `v(2,2)` complex, one-qubit gates.

**Result:** `out`, real, no unit; from 0 to 2.

**It fails when:** `u` or `v` is not a unitary 2 by 2 matrix.

Sources: derived in this repository. Method: docs/methods/distance.md#diamond_distance_one_qubit.

### diamond_distance_from_phases

**In plain words:** Gives the diamond distance between a gate and the identity from the eigenphases of the gate.

**Inputs:** `phases(:)`, real, radians; one or more finite numbers.

**Result:** `out`, real, no unit; from 0 to 2.

**It fails when:** The list is empty, or a phase is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/distance.md#diamond_distance_from_phases.

### canonical_overlap

**In plain words:** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.

**Inputs:** `c(3)` and `e(3)`, real, radians; the Weyl coordinates of the two gates.

**Result:** `out`, complex, no unit; its size is up to 4.

**It fails when:** A coordinate is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/fidelity.md#canonical_overlap.

### canonical_process_fidelity

**In plain words:** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.

**Inputs:** `c(3)` and `e(3)`, real, radians.

**Result:** `out`, real, no unit; from 0 to 1.

**It fails when:** A coordinate is NaN or infinite.

Sources: derived in this repository. Method: docs/methods/fidelity.md#canonical_process_fidelity.

### canonical_average_gate_infidelity

**In plain words:** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. It stays exact when the error is very small.

**Inputs:** `c(3)` and `e(3)`, real, radians.

**Result:** `out`, real, no unit; 0 for equal gates.

**It fails when:** A coordinate is NaN or infinite.

Sources: Nielsen, M. A. (2002), Nielsen, M. A.; Chuang, I. L. (2000). Method: docs/methods/fidelity.md#canonical_average_gate_infidelity.

### three_cnot_angles

**In plain words:** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out(3)`, real, radians.

**It fails when:** A coordinate is NaN or infinite.

Sources: Vatan, F.; Williams, C. (2004). Method: docs/methods/kak.md#three_cnot_angles.

### three_cnot_circuit

**In plain words:** Builds the matrix of the three-CNOT circuit from its three angles.

**Inputs:** `angles(3)`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** An angle is NaN or infinite.

Sources: Vatan, F.; Williams, C. (2004). Method: docs/methods/kak.md#three_cnot_circuit.

### synthesize

**In plain words:** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. Use it to check a decomposition.

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out(4,4)` complex, a unitary matrix equal to `u` up to rounding.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

Sources: Vatan, F.; Williams, C. (2004). Method: docs/methods/kak.md#synthesize.

### mirror_weyl_coordinates

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out(3)`, real, radians.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003). Method: docs/methods/weyl.md#mirror_weyl_coordinates.

### mirror_from_weyl

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.

**Inputs:** `c(3)`, real, radians.

**Result:** `out(3)`, real, radians.

**It fails when:** A coordinate is NaN or infinite.

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003). Method: docs/methods/weyl.md#mirror_from_weyl.

### cnot_count_from_weyl

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.

**Inputs:** `c(3)`, real, radians; `tol`, real, no unit, not negative and finite.

**Result:** `out`, integer from 0 to 3.

**It fails when:** A coordinate is NaN or infinite, or `tol` is negative, NaN or infinite.

Sources: Vatan, F.; Williams, C. (2004), Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003). Method: docs/methods/weyl.md#cnot_count_from_weyl.

### cnot_count

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3).

**Inputs:** `u(4,4)` complex; `tol`, real, no unit, not negative and finite.

**Result:** `out`, integer from 0 to 3.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or `tol` is negative, NaN or infinite.

Sources: a definition. Method: docs/methods/weyl.md#cnot_count.

### is_perfect_entangler

**In plain words:** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.

**Inputs:** `c(3)`, real, radians.

**Result:** `out`, logical.

**It fails when:** A coordinate is NaN or infinite.

**Example:** the program `fortran/example/added.f90` gives this output.

```text
cnot_count_from_weyl: 1 status 0
is_perfect_entangler: T
entangling_power_from_weyl:  0.222222
mirror_from_weyl:  0.785398 0.785398 0.000000
rzz(pi/2) entry (1,1):  0.707107 -0.707107
zsx_angles of rx(pi/2):   1.570796 -1.570796  1.570796 -1.570796
canonical_process_fidelity:  0.500000
cnot_count_from_weyl with NaN: status 257
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Sources: Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003). Method: docs/methods/weyl.md#is_perfect_entangler.

## Functions that the language folders added

The Python folder has these 29 functions of the C library. Each one has an `_f32` form. Angles are in radians. Every input that fails the rules raises `InvalidInputError` in Python (a `ValueError`). The user page `python/README.md` has one section for each function.

**Gates and Euler angles:** `rxx`, `ryy`, `rzz`, `cphase`, `fsim`, `xyx_angles`, `xzx_angles`, `yzy_angles`, `zsx_angles`, `psx_angles`.

**Weyl class:** `entangling_power`, `entangling_power_from_weyl`, `operator_entanglement`, `operator_entanglement_from_weyl`, `operator_schmidt_from_weyl`, `locally_equivalent`, `mirror_from_weyl`, `mirror_weyl_coordinates`, `cnot_count`, `cnot_count_from_weyl`, `is_perfect_entangler`.

**Distance, fidelity and synthesis:** `diamond_distance_one_qubit`, `diamond_distance_from_phases`, `canonical_overlap`, `canonical_process_fidelity`, `canonical_average_gate_infidelity`, `three_cnot_angles`, `three_cnot_circuit`, `synthesize`.

**Example:** `cnot_count_from_weyl((0.5, 0.3, 0.1), 1e-9)` gives `3`. `is_perfect_entangler((0.5, 0.3, 0.1))` gives `True`. `cnot_count_from_weyl((0.5, 0.3, 0.1), -1.0)` raises `invalid_input: tol: must not be negative`.

**COBOL:** The COBOL folder tests the same functions with the reference files, and its page lists each one with its inputs and units: [COBOL page](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md). Angles are in radians. Pass a number `BY VALUE` as a `COMP-2` and a structure `BY REFERENCE`. A wrong input gives a status that is not 0: `rm_unitary_error_kind` gives its kind (1 is `invalid_input`) and `RM-DETAIL-FIELD` names the input. **Example:** `CALL "rm_unitary_cnot_count_from_weyl"` with `c` = 0.5, 0.3, 0.1 and `tol` = 0.000000001 gives status 0 and count 3. With `tol` = -1.0 it gives status 513, kind 1 and the field `tol`.
