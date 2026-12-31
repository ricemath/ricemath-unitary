# Worked examples

These examples show tasks from daily work with gates on one and two qubits. Each result comes from this library.

## Check a pulse against the target gate

A control program aims for a gate that turns one qubit by 0.30 radians around the x axis. The pulse turns it by 0.31 radians, which is 0.01 radians too far. The average gate fidelity compares the two gates and gives a number from 0 to 1.

```rust
use ricemath_unitary::{Complex, average_gate_fidelity, rx};

fn flat(m: &[[Complex<f64>; 2]; 2]) -> Vec<Complex<f64>> {
    m.iter().flatten().copied().collect()
}

fn main() {
    let target = flat(&rx(0.30_f64).unwrap());
    let pulse = flat(&rx(0.31_f64).unwrap());
    let f = average_gate_fidelity(2, &target, &pulse).unwrap();
    println!("average gate fidelity {f:.6}");
}
```

```python
import pyrmathunitary as unitary

target = unitary.rx(0.30)
pulse = unitary.rx(0.31)
f = unitary.average_gate_fidelity(2, target[0] + target[1], pulse[0] + pulse[1])
print(f"average gate fidelity {f:.6f}")
```

```text
average gate fidelity 0.999983
```

The result is 0.999983, so the pulse loses only 0.000017 of the fidelity and the 0.01 radian error is small.

## Find the class of a two-qubit gate

A compiler gets a two-qubit gate with the three angles 0.5, 0.25 and -0.125 radians. The Weyl chamber coordinates give three numbers that name the class of the gate. Two gates with the same numbers can be turned into each other with one-qubit gates.

```rust
use ricemath_unitary::{canonical_gate, weyl_coordinates};

fn main() {
    let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let c = weyl_coordinates(&g).unwrap();
    println!("weyl {:.6} {:.6} {:.6}", c[0], c[1], c[2]);
}
```

```python
import pyrmathunitary as unitary

g = unitary.canonical_gate(0.5, 0.25, -0.125)
c = unitary.weyl_coordinates(g)
print(f"weyl {c[0]:.6f} {c[1]:.6f} {c[2]:.6f}")
```

```text
weyl 0.500000 0.250000 -0.125000
```

The result gives the same three numbers, so the gate is in the chamber form and the compiler can compare it with other gates by these numbers.

## Read the entries of a product of two gates

A device applies a rotation of 0.5 radians around x to the first qubit and a rotation of 0.25 radians around y to the second qubit. The product of the two one-qubit gates is one two-qubit gate with 4 rows and 4 columns. Each entry is a product of one entry of each one-qubit gate.

```rust
use ricemath_unitary::{kron, rx, ry};

fn main() {
    let m = kron(&rx(0.5_f64).unwrap(), &ry(0.25_f64).unwrap()).unwrap();
    println!("entry 0,0 {:.6} entry 3,3 {:.6}", m[0][0].re, m[3][3].re);
}
```

```python
import pyrmathunitary as unitary

m = unitary.kron(unitary.rx(0.5), unitary.ry(0.25))
print(f"entry 0,0 {m[0][0].real:.6f} entry 3,3 {m[3][3].real:.6f}")
```

```text
entry 0,0 0.961353 entry 3,3 0.961353
```

The two entries are equal, so a check of the product can compare the entries with the cosines of the half angles in radians.
