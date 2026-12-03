// Package unitarycgo provides the Rust results through the optional C library.
// It requires cgo, a C compiler, and target/release/libricemath_unitary_capi.a;
// build that archive with cargo build --release -p ricemath-unitary-capi.
// The pure Go package unitary is the default and needs no C toolchain.
//
// Functions use unitary's complex, matrix, Euler, eigen, chamber, local-factor,
// and KAK types. Unsuffixed functions use float64; F32 functions use float32.
// Errors have unitary's InvalidInputError and NoValueError types and sentinels.
// Each call owns its error detail and output storage, allowing concurrent calls.
// With cgo disabled this package contains documentation only.
//
// Functions available only in the pure Go package (besides complex constructors
// and methods and chamber-move constructors):
// MirrorWeylCoordinates, MirrorFromWeyl, CnotCountFromWeyl, CnotCount, IsPerfectEntangler, XyxAngles, XzxAngles, YzyAngles, Rxx, Ryy, Rzz, Cphase, Fsim, Controlled, CanonicalOverlap, CanonicalProcessFidelity, CanonicalAverageGateInfidelity, ZsxAngles, PsxAngles, ThreeCnotAngles, ThreeCnotCircuit, Synthesize, OperatorSchmidtFromWeyl, OperatorEntanglementFromWeyl, OperatorEntanglement, EntanglingPowerFromWeyl, EntanglingPower, LocallyEquivalent, DiamondDistanceFromPhases, DiamondDistanceOneQubit.
package unitarycgo
