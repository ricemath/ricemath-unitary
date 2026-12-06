# Expansion after release 0.1

This is a proposed scope, not a change to PLAN.md or an authorization to implement.
Evidence: PLAN.md (Scope, adjustments 1–6, Later, C1–C10), PROVENANCE.md,
docs/sverif/dod.md (D1.11–12, D5.1–11), all 23 spec function lists and signatures,
src/lib.rs public modules/re-exports, and src/types.rs result layouts.
The suggestions below are design inferences from those inputs, not upstream API claims.

SKIPPED: upstream documentation and adjacent module docstrings at the pinned versions.
The session prohibits network access; no download was attempted and no local upstream
text was used. Source licences below are recorded from PROVENANCE.md, not independently
reverified. No upstream code, restricted source, reference value or external dataset was used.
A later source-reading row must check the pinned documentation and licence before relying on it.
Paper/book citations retain `read: none`, `locator: missing`; no text or equation locator is inferred.

## Baseline reconciliation

PLAN.md's Later list predates implemented specs. XYX is in spec/euler_other.yaml;
PSX/ZSX in spec/euler_sx.yaml; minimal CNOT counts in spec/weyl_class.yaml;
three-CNOT angles, circuit matrices and synthesize in spec/synthesis.yaml; phase-input
and one-qubit diamond distance in spec/diamond.yaml. These are not new candidates.
They are callable through public modules even where src/lib.rs omits a root re-export.
The Python ctypes package and multiple language bindings also exist according to the done bar;
they are not proposed anew. Calculator pages/platform coverage are delivery work, not functions.

## Reading the estimates

All signature sketches imply `pub fn` and `<T: Float>` unless a const parameter is shown.
Existing types retain their layout; proposed types are explicitly marked. Angles are radians.
O means an independent mpmath 1.4.1 calculation at 60 digits; X means numpy 2.5.5 /
scipy 1.18.1 in float64; P means algebraic properties in Rust. Every shipped function
needs all three routes, f32/f64 fixtures generated independently of Rust, and the C9 mirror.
Draft fixtures and test paths below are future artifacts, not files made by this row.

Licence key R: repository definitions under MIT OR Apache-2.0; book/paper only cited,
with reproduction/data terms unresolved if text, figures or tables are later imported.
Licence key V: mpmath/numpy/scipy versions above, BSD-3-Clause per PROVENANCE.md;
value generation only. No dataset is proposed. Any future gate net or calibration data
needs its own source terms and owner check before acquisition.

An m row is at most 40 minutes of writing, plus separate test work. `K=1m` means one
Rust function, spec, independent oracle/mirror and generated fixtures; `K=2m` separates
oracle preparation from implementation. These estimates assume approved seed scaffolding:
new module/root/type edits and tools/fixture edits require their own authorized preparation rows.
Each candidate also needs separate binding rows: C +1m, wasm +1m, Go pure +1m,
Go cgo +1m, ctypes +1m; pyo3 +1m if adopted/present (D5.11). Thus K=1–2m becomes
6–8m through those surfaces, not one task. Existing Perl/MATLAB/Excel/XLL surfaces need
separate coverage decisions and estimates before their done bar can include an addition.
No new runtime dependency, allocation, lint exception or lint checker is assumed.
Larger entries are bounded research/preparation chains, never single oversized m rows.

## Candidate table

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Oracle routes | Size | Needs / ownership |
|---|---|---|---|---|---|---|
| C1 Convenience | `zyz_rebuild(a: &EulerAngles<T>) -> Result<Mat2<T>, Error>` | Restore a stored angle result including phase without hand multiplying gates (spec/euler_zyz.yaml round-trip definition). | Euler topic: Nielsen and Chuang, unread; R + V. | O independent closed entries; X matrix products; P angle/operator round trip. | K=1m + binding rows above. | No new type/tool; approve unrestricted finite input angles and field error policy; draft zyz_rebuild.yaml. |
| C2 Convenience | `kak_rebuild(k: &KakDecomposition<T>) -> Result<Mat4<T>, Error>` | Reconstruct edited decomposition data including global phase instead of using synthesize's fixed circuit phase (spec/kak.yaml, spec/synthesis.yaml). | KAK topic: Vatan and Williams (2004), unread; R + V. | O direct tensor/product; X expm/product; P KAK round trip. | K=2m + binding rows above. | Set factor validation/polish policy; no new type/tool; draft kak_rebuild.yaml. |
| C3 Convenience | `normalized_phase_distance(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>` | Compare errors across dimensions on a common [0,1] scale (spec/distance.yaml Frobenius definition). | Repository metric definition; R + V. | O minimization over phase; X independent norm/trace identity; P scaling and phase invariance. | K=1m + binding rows above. | Approve normalization by sqrt(2d), stable near equality; no new tool; draft normalized_phase_distance.yaml. |
| C4 Convenience | `is_perfect_entangler_operator(u: &Mat4<T>) -> Result<bool, Error>` | Classify an operator without first extracting c (spec/weyl_class.yaml only exposes the coordinate predicate). | Zhang et al. (2003), unread; R + V. | O spectral convex hull; X eigvals/hull; P local invariance and coordinate agreement. | K=1m + binding rows above. | Approve boundary tolerance inherited from coordinate predicate; no new tool; draft perfect_entangler_operator.yaml. |
| C5 Convenience | `zyz_angles_batch(u: &[Mat2<T>], out: &mut [EulerAngles<T>]) -> Result<(), Error>` | Process caller-owned gate arrays without allocating results (PLAN.md no-allocation rationale and spec/euler_zyz.yaml). | Repository scalar contract / Euler topic; R + V. | O independent per-element values; X batched matrix rebuild; P scalar agreement, empty/mismatched lengths. | K=2m + binding rows above; binding array APIs may need 2m each. | Decide prefix writes versus transactional validation, error index and alias contracts; no threads/SIMD dependency. |
| C6 Convenience | `special_unitary2(u: &Mat2<T>) -> Result<(Mat2<T>, T), Error>` | Obtain a phase and SU(2) factor in the same form as the existing SU(4) helper (spec/special.yaml; Euler phase topic). | Nielsen and Chuang; Higham, unread; R + V. | O eighe polar + determinant; X scipy polar; P reconstruction, det=1 and branch behavior. | K=2m + binding rows above. | Fix determinant square-root branch and its phase ties; no new type/tool; draft special_unitary2.yaml. |
| S1 Sibling | `synthesize_cnot_steps(u: &Mat4<T>, tol: T) -> Result<CnotCircuit<T>, Error>` (`CnotCircuit` proposed) | Return executable minimal-count gates, rather than the already available synthesized matrix (PLAN.md Later; spec/synthesis.yaml). | Vatan and Williams (2004), unread; R + V. | O literal circuit reconstruction; X independent products; P count-class agreement and reconstruction. | At least 4m core rows: circuit type/contract, oracle, 0–2 CNOT cases, 3-CNOT extraction; then bindings. | QUANTUM-3; original omission is partly obsolete: count/matrix exist, minimal step output does not. Research required for degenerate cases; approve fixed capacity and approximation tolerance. |
| S2 Sibling | `solovay_kitaev(u: &Mat2<T>, net: &GateNet<T>, out: &mut [GateId], depth: u32) -> Result<usize, Error>` (types proposed) | Approximate a one-qubit gate over a caller's finite gate set (PLAN.md adjustment 2). | PLAN.md names topic; no eligible method text read; R + V for validation only. | O high-precision word product; X independent products; P error bound, inverse words, output capacity. | Research first; at least 6m core rows for contracts, net/search, commutator, recursion, oracle, edge tests; then bindings. | QUANTUM-3; original gate-set/net/search reason still holds: separate release. Source admission/licence check needed for any new paper; caller-owned net data terms require owner check. |
| S3 Sibling | `quantum_shannon3(u: &[[Complex<T>; 8]; 8], out: &mut [GateStep<T>]) -> Result<usize, Error>` (type proposed) | Decompose three-qubit gates after the two-qubit KAK stage (PLAN.md adjustment 3 and Later). | Nielsen and Chuang topic only, unread; R + V. | O independent 8x8 reconstruction; X decomposition residual; P unitarity, ordering and capacity. | Research first; at least 6m core rows for types, eigensolver, factorization, circuit lowering, oracle, degeneracies; then bindings. | QUANTUM-3; original one/two-qubit limit still holds. New fixed-size linear algebra and method research; no other crate without approval. |
| A1 Adjacent | `diamond_distance_two_qubit(u: &Mat4<T>, v: &Mat4<T>) -> Result<T, Error>` | Avoid computing eigenphases externally for the existing phase-distance routine (spec/diamond.yaml). | Existing phase formula only; original cited text is outside current provenance and is not read; R + V. | O independently optimized spectral hull; X eigvals/hull; P phase invariance, range [0,2], phase-input agreement. | At least 3m core rows: spectral solver, oracle, wrapper; then bindings. | QUANTUM-5 per PLAN.md; boundary decision needed before work here. General complex unitary eigensolver cannot be replaced by the symmetric-only helper; eligible source research required. |
| A2 Adjacent | `channel_process_fidelity(d: usize, choi_u: &[Complex<T>], choi_v: &[Complex<T>]) -> Result<T, Error>` | Compare noisy channels where unitary overlap is insufficient (PLAN.md sibling ricemath-qinfo boundary; spec/fidelity.yaml unitary domain). | Nielsen and Chuang channel topic, unread; R + V. | O PSD spectral fidelity; X independent scipy eigensystem; P unitary-channel reduction, trace normalization and invalid PSD. | Research first; at least 4m core rows for normalization, PSD solver, oracle, implementation; then bindings. | Recommend ricemath-qinfo; catalog row id unavailable, owner must assign. Decide squared fidelity and Choi convention; no dependency from this crate. |
| A3 Adjacent | `polar_unitary2(a: &Mat2<T>) -> Result<Mat2<T>, Error>` | Repair measured matrices that fall outside this crate's C4 acceptance window (PLAN.md C4/C6). | Higham matrix-functions topic, unread; R + V. | O SVD polar; X scipy polar; P unitary result and nearest-factor residual. | K=2m after research/conditioning contract + binding rows above. | Recommend numerical linear-algebra catalog crate, id unavailable; owner assigns. Singular/nonunique inputs and conditioning need a new contract, not a relaxation of C4. |

## Proposed spec boundaries

The five drafts use the same top-level fields as spec/. They do not claim measured
bounds, implemented tests or existing fixtures. Future test names are given as
Given/When/Then behaviors; numeric tolerance factors must be generated by an independent
mirror before implementation. No reference fixtures are written in this row.
C2 deliberately validates all local factors, then polishes each, following C4/C6;
this policy needs owner agreement before it becomes a fixed work packet.
S2/S3/A1/A2/A3 are research-gated scopes, not implementation-ready method specifications.

## Ranked candidates and decisions before work

1. C1 zyz_rebuild — approve finite unrestricted angles and `a` as the invalid-input field; [draft](proposed/zyz_rebuild.yaml).
2. C4 is_perfect_entangler_operator — approve the inherited boundary snap and error propagation; [draft](proposed/perfect_entangler_operator.yaml).
3. C3 normalized_phase_distance — approve sqrt(2d) normalization on supplied entries and relative small-distance bounds; [draft](proposed/normalized_phase_distance.yaml).
4. C2 kak_rebuild — approve factor polishing, validation order and unrestricted finite c; [draft](proposed/kak_rebuild.yaml).
5. C6 special_unitary2 — decide determinant branch at the negative-real cut and coordinate with Euler phase conventions; [draft](proposed/special_unitary2.yaml).
6. C5 zyz_angles_batch — decide index reporting, output mutation on error and binding batch shape.
7. S1 synthesize_cnot_steps — approve fixed circuit type, minimal-count tolerance and a source-research/preparation chain.
8. A1 diamond_distance_two_qubit — assign QUANTUM-5 ownership and authorize spectral-solver research.
9. A3 polar_unitary2 — assign catalog ownership and settle singular/nonunique behavior without changing C4.
10. A2 channel_process_fidelity — assign the ricemath-qinfo catalog row and approve Choi/fidelity normalization.
11. S2 solovay_kitaev — approve a separate release, source admission, bounded search and gate-net data terms.
12. S3 quantum_shannon3 — approve the larger-qubit scope, circuit representation and solver/research chain.
