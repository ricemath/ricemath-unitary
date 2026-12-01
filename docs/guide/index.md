# Choose a quantum gate function

Find Rust functions for quantum gate matrices, Euler angles, KAK (Cartan) decomposition, Weyl chamber coordinates, Makhlin invariants, gate fidelity and unitary distance.
Angles, phases and coordinates are in radians; matrix entries, invariants, fidelities and distances are dimensionless.

## What you can compute

- [Euler angles of a single-qubit gate](euler-angles-of-a-single-qubit-gate.md): Extract ZYZ, ZXZ or U3 angles and the global phase of a one-qubit unitary.
- [Build quantum gate matrices](build-quantum-gate-matrices.md): Construct Rx, Ry, Rz, U3, canonical gates and Kronecker (tensor) products.
- [KAK decomposition of a two-qubit gate](kak-decomposition-of-a-two-qubit-gate.md): Extract local gates, canonical coordinates and global phase with the Cartan decomposition.
- [Weyl chamber coordinates and Makhlin invariants](weyl-chamber-coordinates-and-makhlin-invariants.md): Describe the local equivalence class of a two-qubit gate.
- [Average gate fidelity and unitary distance](average-gate-fidelity-and-unitary-distance.md): Compare unitary operators with process fidelity, average fidelity, infidelity or matrix distance.

## Which function do I need?

| Question or common synonym | Function | Guide |
|---|---|---|
| How do I extract single-qubit rotation angles, Euler angles or U3 parameters? | `zyz_angles`, `zxz_angles`, `u3_angles` | [Extract Euler angles and global phase](euler-angles-of-a-single-qubit-gate.md) |
| How do I build Pauli-axis rotations or a U3 matrix from radians? | `rx`, `ry`, `rz`, `u3` | [Build quantum gate matrices](build-quantum-gate-matrices.md) |
| How do I form a tensor product or Kronecker product of single-qubit gates? | `kron` | [Build a two-qubit product gate](build-quantum-gate-matrices.md) |
| How do I construct the canonical interaction exp(i (a XX + b YY + c ZZ))? | `canonical_gate` | [Build a canonical gate](build-quantum-gate-matrices.md) |
| How do I split a two-qubit gate into local gates and an interaction using KAK or Cartan decomposition? | `kak_decompose` | [Extract KAK factors](kak-decomposition-of-a-two-qubit-gate.md) |
| How do I compare two-qubit gates up to local operations, or find nonlocal coordinates? | `weyl_coordinates`, `makhlin_invariants`, `makhlin_from_weyl` | [Compute Weyl coordinates and Makhlin local invariants](weyl-chamber-coordinates-and-makhlin-invariants.md) |
| How do I compare a target and implemented unitary using process or entanglement fidelity? | `process_fidelity` | [Compute gate fidelities](average-gate-fidelity-and-unitary-distance.md) |
| How do I compute average gate fidelity or gate error near equal gates? | `average_gate_fidelity`, `average_gate_infidelity` | [Compute average fidelity and stable infidelity](average-gate-fidelity-and-unitary-distance.md) |
| How do I measure Frobenius distance, or ignore a global phase when comparing gates? | `frobenius_distance`, `phase_invariant_distance` | [Compute unitary distances](average-gate-fidelity-and-unitary-distance.md) |

All task groups in the [README](../../README.md) have a guide above.
Each guide gives input rules, errors, fixture bounds and a runnable example.
For the complete public API, including matrix diagnostics and decomposition helpers, use the [README function index](../../README.md#function-index).
