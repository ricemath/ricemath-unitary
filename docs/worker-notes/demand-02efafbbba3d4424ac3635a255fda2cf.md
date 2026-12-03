I will inspect the C ABI and existing Perl distribution, then write failing binding tests.
I will implement table-driven FFI calls and structured errors within the authorized files.
Missing C exports will use the explicit exception; the full gate will verify the result.
The existing C API lacks 17 required exports; I will use the explicit C-export exception and preserve existing ABI order.
The initial Perl test fails on missing exports as required. Added the missing C exports and smoke calls; implementing Perl records and conversions next.
Implemented all 60 table-generated Perl exports, ABI records, loader and structured error classes; checking the first end-to-end calls.
Focused binding calls exposed a relative-path loader bug; canonicalized the module path before finding the repository. Resolving strict Perl lint findings.
The focused test now passes. Generating independent Rust-core bit digests for two inputs per function and both precisions, then adding error and POD checks.
