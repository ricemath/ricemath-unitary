step "number forms: exact input types (src/number.rs, tests/number_types.rs)"
cargo test --offline --lib number:: --test number_types
node --test tests/number_types_sdist.mjs
