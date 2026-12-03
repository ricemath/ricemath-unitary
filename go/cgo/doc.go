// Package unitarycgo returns Rust results through the optional C library.
// It needs cgo, a C compiler, and target/release/libricemath_unitary_capi.a;
// build it with cargo build --release -p ricemath-unitary-capi. Pure Go unitary is the default.
// It uses unitary's complex, matrix, Euler, eigen, chamber, local-factor and KAK types.
// Unsuffixed functions use float64; F32 functions use float32. Errors use unitary's concrete types.
// Only pure Go provides these functions (besides complex and chamber-move constructors and methods):
// MirrorWeylCoordinates, MirrorFromWeyl, CnotCountFromWeyl, CnotCount, IsPerfectEntangler, XyxAngles, XzxAngles, YzyAngles, Rxx, Ryy, Rzz, Cphase, Fsim, Controlled, CanonicalOverlap, CanonicalProcessFidelity, CanonicalAverageGateInfidelity, ZsxAngles, PsxAngles, ThreeCnotAngles, ThreeCnotCircuit, Synthesize, OperatorSchmidtFromWeyl, OperatorEntanglementFromWeyl, OperatorEntanglement, EntanglingPowerFromWeyl, EntanglingPower, LocallyEquivalent, DiamondDistanceFromPhases, DiamondDistanceOneQubit.
package unitarycgo
