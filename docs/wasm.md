# WebAssembly module and JavaScript wrapper
The `wasm/` crate builds a standalone module with a plain C ABI, no imports, and no binding generator or npm dependency.
One instance serves one thread, allocates argument/result lists, and traps on a Rust panic.
## Status
| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports, 19 fixed-size functions | done |
| 2 | The 7 slice functions | planned |
| 3 | JavaScript wrapper wasm/js/ with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |
## Module ABI
All exports below have the prefix `rm_unitary_wasm_`; addresses are unsigned 32-bit byte offsets in exported `memory`.
| Export suffix | Arguments → result | Meaning |
|---|---|---|
| args | count: u32 → u32 | Resize and zero argument list; return its address |
| call / call_f32 | function: u32 → i32 | Compute in f64 / f32; both read and write flat f64 lists |
| result_ptr / result_len | → u32 | Result address / number of f64 values |
| detail_ptr | → u32 | Last-call detail address |
| function_count / function_name | → u32 / function: u32 → u32 | 26 / static NUL-terminated name, or 0 for unknown number |
| kind_name / version | code: i32 → u32 / → u32 | Static NUL-terminated kind / core version text |
Call order: call `args(count)`, refresh the memory view and fill that many f64 values, call `call(number)` or `call_f32(number)`, then read results on status 0 or detail on error. Refresh views after calls that may grow memory; copy results before the next call. Argument addresses last until the next `args`; result addresses last until the next call; the detail is overwritten by each call. Empty results have length zero; do not dereference their address.
Matrices are re, im pairs in row-major order (Mat2: 8 f64 values; Mat4: 32). Every input is rounded to the computation type and every result converted to f64; angles are radians. No function takes a callback.
Detail layout (208 bytes): code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field NUL-terminated UTF-8 char[32] at 48, reason char[128] at 80. Numeric fields and set are currently zero. Success clears the entire detail; errors empty the results.
Codes are kind + 256 * (position + 1) for a known zero-based C argument position, otherwise kind alone: 0 ok, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error, 100 bad_call. Core errors preserve the C argument names and codes; `kind_name` decodes the low byte, returning `unknown` for other kinds. A wasm panic traps. Unknown numbers, wrong counts, and part 2 calls return 100 with an empty field and an explanatory reason.
| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | average_gate_fidelity | part 2 | part 2 |
| 1 | average_gate_infidelity | part 2 | part 2 |
| 2 | canonical_gate | a, b, c | Mat4 |
| 3 | frobenius_distance | part 2 | part 2 |
| 4 | from_magic_basis | y: Mat4 | Mat4 |
| 5 | kak_decompose | u: Mat4 | phase, a0: Mat2, a1: Mat2, c[3], b0: Mat2, b1: Mat2 (36) |
| 6 | kron | a: Mat2, b: Mat2 | Mat4 |
| 7 | kron_factor | u: Mat4 | phase, a: Mat2, b: Mat2 (17) |
| 8 | magic_basis | u: Mat4 | Mat4 |
| 9 | makhlin_from_weyl | c[3] | re G1, im G1, G2 |
| 10 | makhlin_invariants | u: Mat4 | re G1, im G1, G2 |
| 11 | phase_invariant_distance | part 2 | part 2 |
| 12 | process_fidelity | part 2 | part 2 |
| 13 | rx | theta | Mat2 |
| 14 | ry | theta | Mat2 |
| 15 | rz | theta | Mat2 |
| 16 | special_unitary | u: Mat4 | x: Mat4, g (33) |
| 17 | symmetric_unitary_eigen | m: Mat4 | phases[4], o[4][4] real row-major (20) |
| 18 | trace_overlap | part 2 | part 2 |
| 19 | u3 | theta, phi, lambda | Mat2 |
| 20 | u3_angles | u: Mat2 | theta, phi, lambda, phase |
| 21 | unitarity_defect | part 2 | part 2 |
| 22 | weyl_chamber | phases[4] | theta[4], raw[3], c[3], moves[10] as kind/a/b, count (41) |
| 23 | weyl_coordinates | u: Mat4 | c[3] |
| 24 | zxz_angles | u: Mat2 | theta, phi, lambda, phase |
| 25 | zyz_angles | u: Mat2 | theta, phi, lambda, phase |
Move kinds: 0 unused (a=b=0), 1 shift (axis a, multiple b of pi/2), 2 swap (a,b), 3 flip signs (a,b); all ten slots, indices, kinds, and count are f64 values.
