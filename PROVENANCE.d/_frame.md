# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use | Read |
|---|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` | none (called for values; source not read) |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64), random inputs and the float64 and float32 mirror of the methods in the generator (tolerance factors) | none (called for values; source not read) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: `scipy.linalg.expm`, `scipy.linalg.polar` | none (called for values; source not read) |
| Nielsen, M. A. and Chuang, I. L., Quantum Computation and Quantum Information | as published | book (cite) | text | gates, Euler angles, fidelities; not read for the seed (`read: none`) | none |
| Tucci (2005), Vatan and Williams (2004), Zhang, Vala, Sastry and Whaley (2003), Makhlin (2002), Nielsen (2002) | as published | papers (cite) | text | the KAK decomposition, the magic basis, the Weyl chamber, the local invariants, the average gate fidelity; not read for the seed (`read: none`) | none |
| Higham, N. J., Functions of Matrices; Cardoso and Souloumiac (1996) | as published | book and paper (cite) | text | the Newton-Schulz polar iteration, joint Jacobi diagonalization; not read for the seed (`read: none`) | none |
| Qiskit, Cirq, toqito | not installed | Apache-2.0, Apache-2.0, MIT | nothing | named by the plan as comparison packages; not installed, not read, not called | none |
<!-- parts -->

The Rust code is written new from the mathematical definitions. The method details (the unitarity rule
`2^-10`, the Newton-Schulz polish, the joint Jacobi rotation and its stop rule, the chamber steps and the
snap on the face `c0 = pi/4`, the pivot rule of `kron_factor`, the stable form of the infidelity) were
written in the seed session and checked against the oracle and the float mirror.

The packages mpmath, numpy and scipy were called for values in the oracle environment
(`ricemath-oracles`). Their source was not read to write the Rust code or the mirror.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, LAPACK
translations under GPL and any other GPL or LGPL code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of Qiskit, of Cirq, of toqito or of QuTiP while writing this repository. Nothing
was downloaded. Books and papers are cited with `read: none`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
