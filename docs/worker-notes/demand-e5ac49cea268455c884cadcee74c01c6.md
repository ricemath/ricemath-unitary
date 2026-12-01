# Worker notes: UNITARY-CNOT-COUNT-AND-PERFECT-ENTANGLER
Plan: add cnot_count_from_weyl, cnot_count, is_perfect_entangler to src/weyl.rs; tests/weyl_class.rs first, then generator, spec.
Why: PLAN.md Later row. Edit only the named file set.
- wrote tests/weyl_class.rs and generator; ran generator; next src/weyl.rs and spec.
- fixed generator index bug; wrote src/weyl.rs fns and spec; running focused tests.
- fixed out-of-chamber face rows; reran; next gate.
- 2026-12-01T16:53:43Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: docs/worker-notes/demand-e5ac49cea268455c884cadcee74c01c6.md, spec/weyl_class.yaml, src/weyl.rs, tests/data/weyl_class.tsv, tests/data/weyl_class_f32.tsv, tests/weyl_class.rs, tools/oracle/gen_weyl_class.py.
- compacting to meet 400-line limit (was 536).
- using seed Makhlin helpers and common parser to cut lines; rows identical.
- trimmed lines; regenerated; gate run done.
Done: gate GREEN; added lines outside tests/data per numstat checked. Rows identical through refactor.
Final: 400 added lines outside tests/data (notes aside); gate rerun.
