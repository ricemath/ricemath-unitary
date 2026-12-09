# Milestone UNITARY-MS-RELEASE-934b223a: Release: the next version

- UNITARY-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 80f6c9f6c6bb868e0f4329a3c377ac31bd67f6ef
- UNITARY-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-unitary: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | afb30a11a30fd1146d97ab117f37f95786f9deef
- UNITARY-PYTHON-PYO3-PYRMUNITARY | Python pyrmunitary by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - UNITARY-PYTHON-PYO3-PYRMUNITARY-1 | pyrmunitary pyo3 (a): Cargo package python/pyo3 and exception classes of pyrmunitary._native_pyo3 | ece48812e657d38f785d44f46d871f50bbd4b6c6
  - UNITARY-PYTHON-PYO3-PYRMUNITARY-2 | pyrmunitary pyo3 (b): every public function of the ctypes package in the pyo3 module, with parity test and .pyi stubs | 0aa3344a54a5558b6b4909afcdda56bab0a9490a
  - UNITARY-PYTHON-PYO3-PYRMUNITARY-3 | pyrmunitary pyo3 (c): import switch, replay through pyo3, maturin wheel, wheels workflow, gate wheel step and docs | 1f286a718ec2fd3340fba6f83640c09c0edee79e
  - UNITARY-PYTHON-WHEEL-PYRMUNITARY | Python wheel pyrmunitary: the Rust C library inside a platform wheel, import package pyrmunitary, gate step, wheel workflow | 472c9746adc87d2aa289f770ddbee5d59097ca34
- UNITARY-SVERIF-4-RECHECK-1 | Unitary SVERIF recheck 1: check the open findings again after the fix rows, write the new grade and the next follow-ups | e8f9168385cd61091b7897dbf4a0b63e99030d61
  - UNITARY-SVERIF-FIX-1-INFIDELITY | Preserve relative f32 infidelity accuracy for near-equal gates | 5dc1633510f9c91fdc267bc71677b3ef9729a77e
  - UNITARY-SVERIF-FIX-2-SEED-CHECKS | Complete the seed-function SVERIF checks | 3f1cfee8432f123383483e634d002fd11d3d8a7e
  - UNITARY-SVERIF-FIX-3-EXTENDED-CHECKS | Complete the extended-function oracle checks | b0e066f01a2d0c103686044c26f4bed14c4a9a5b
  - UNITARY-SVERIF-FIX-4-BINDING-CHECKS | Complete eligible binding verification | bb19e8020ebf9ab176a12f1584ca2b03ac39e408
  - UNITARY-SVERIF-FIX-5-DOCS | State numeric policies and reconcile release documentation | 8dae4c1764d6f8fe5dbb528cba9c209f9ffd407a
