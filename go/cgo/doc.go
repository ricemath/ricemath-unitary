// Package unitarycgo returns Rust results through the optional C library.
// It needs cgo, a C compiler, and target/release/libricemath_unitary_capi.a;
// build it with cargo build --release -p ricemath-unitary-capi. Pure Go unitary is the default.
//
// This package is for tests in a clone of this repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
//
// It uses unitary's complex, matrix, Euler, eigen, chamber, local-factor and KAK types.
// Unsuffixed functions use float64; F32 functions use float32. Errors use unitary's concrete types.
// Only pure Go provides these functions (besides complex and chamber-move constructors and methods):
// MirrorWeylCoordinates, MirrorFromWeyl, CnotCountFromWeyl, CnotCount, IsPerfectEntangler, XyxAngles, XzxAngles, YzyAngles, Rxx, Ryy, Rzz, Cphase, Fsim, Controlled, CanonicalOverlap, CanonicalProcessFidelity, CanonicalAverageGateInfidelity, ZsxAngles, PsxAngles, ThreeCnotAngles, ThreeCnotCircuit, Synthesize, OperatorSchmidtFromWeyl, OperatorEntanglementFromWeyl, OperatorEntanglement, EntanglingPowerFromWeyl, EntanglingPower, LocallyEquivalent, DiamondDistanceFromPhases, DiamondDistanceOneQubit.
package unitarycgo
