# pyrmathunitary

Quantum gate decomposition for Python: Euler angles (ZYZ, ZXZ, U3), the two-qubit KAK
decomposition, Weyl chamber coordinates, Makhlin invariants, gate fidelities and unitary
distances, in f64 and f32. The package calls the C library of the Rust crate
`ricemath-unitary` through `ctypes`; the platform wheel contains that library, and the
package has no runtime dependency.

```sh
pip install pyrmathunitary
```

```python
import pyrmathunitary

print(pyrmathunitary.zyz_angles(pyrmathunitary.ry(0.5)))
```

Licence: MIT OR Apache-2.0. Source and documentation:
https://github.com/ricemath/ricemath-unitary-rust
