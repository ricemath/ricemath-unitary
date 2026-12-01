# Worker notes: UNITARY-DOCS-README-AND-PACKAGE-METADATA

- Plan: rewrite README.md (8 sections), edit Cargo.toml description/keywords/categories, add docs/metadata.toml and
  tests/doc_examples.rs (one test per README Rust block). Why: search-ready, checked docs.
- Facts come from src/, spec/, docs/validation-report.json, PLAN.md only.
- Minute 1: read AGENTS, lib.rs, README, report. Next: signatures, spec citations, euler_other.
- Found: xyx/xzx/yzy_angles are not re-exported at the root; listed below the table, lib.rs left unchanged.
- Wrote README, metadata, tests. rustfmt reformatted one block, so the README copy was matched to it.
- Done: tools/gate.sh ended GATE GREEN. The docs/guide/ links point to pages the next two rows write.
