//go:build cgo

package unitarycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_unitary_capi.a -ldl -lpthread -lm
#include "ricemath_unitary.h"
#include <string.h>
// Scalar buffers are copied into aligned C structs, never reinterpreted as Go structs.
#define JOIN_INNER(a,b) a##b
#define JOIN(a,b) JOIN_INNER(a,b)
#define BINDINGS(S,T) \
static int32_t JOIN(call,S)(int fn, const T *a, size_t d, size_t nu, size_t nv, T *y, int32_t *moves, rm_unitary_error_detail *detail) { \
 JOIN(rm_unitary_mat4,S) m; JOIN(rm_unitary_mat2,S) u2,v2; JOIN(rm_unitary_complex,S) u[256]={0},v[256]={0}; \
 memcpy(&m,a,sizeof m); memcpy(&u2,a,sizeof u2); memcpy(&v2,a+8,sizeof v2); \
 if(nu<=256) memcpy(u,a,nu*sizeof *u); if(nv<=256) memcpy(v,a+2*nu,nv*sizeof *v); \
 switch(fn) { \
 case 0: { JOIN(rm_unitary_mat2,S) out; int32_t s=JOIN(rm_unitary_rx,S)(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 1: { JOIN(rm_unitary_mat2,S) out; int32_t s=JOIN(rm_unitary_ry,S)(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 2: { JOIN(rm_unitary_mat2,S) out; int32_t s=JOIN(rm_unitary_rz,S)(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 3: { JOIN(rm_unitary_mat2,S) out; int32_t s=JOIN(rm_unitary_u3,S)(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 4: { JOIN(rm_unitary_mat4,S) out; int32_t s=JOIN(rm_unitary_canonical_gate,S)(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 5: { JOIN(rm_unitary_mat4,S) out; int32_t s=JOIN(rm_unitary_kron,S)(&u2,&v2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 6: { JOIN(rm_unitary_euler_angles,S) out; int32_t s=JOIN(rm_unitary_zyz_angles,S)(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 7: { JOIN(rm_unitary_euler_angles,S) out; int32_t s=JOIN(rm_unitary_u3_angles,S)(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 8: { JOIN(rm_unitary_euler_angles,S) out; int32_t s=JOIN(rm_unitary_zxz_angles,S)(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 9: { JOIN(rm_unitary_mat4,S) out; int32_t s=JOIN(rm_unitary_magic_basis,S)(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 10: { JOIN(rm_unitary_mat4,S) out; int32_t s=JOIN(rm_unitary_from_magic_basis,S)(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 11: { JOIN(rm_unitary_symmetric_eigen,S) out; int32_t s=JOIN(rm_unitary_symmetric_unitary_eigen,S)(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 12: { JOIN(rm_unitary_chamber_reduction,S) out; int32_t s=JOIN(rm_unitary_weyl_chamber,S)(a,&out,detail); if(s==0) { memcpy(y,out.theta,4*sizeof *y); memcpy(y+4,out.raw,3*sizeof *y); memcpy(y+7,out.c,3*sizeof *y); moves[0]=(int32_t)out.count; for(int i=0;i<10;i++){ moves[1+3*i]=out.moves[i].kind; moves[2+3*i]=out.moves[i].a; moves[3+3*i]=out.moves[i].b; } } return s; } \
 case 13: { T out[3]; int32_t s=JOIN(rm_unitary_weyl_coordinates,S)(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 14: { T out[3]; int32_t s=JOIN(rm_unitary_makhlin_invariants,S)(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 15: { T out[3]; int32_t s=JOIN(rm_unitary_makhlin_from_weyl,S)(a,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 16: { JOIN(rm_unitary_kak_decomposition,S) out; int32_t s=JOIN(rm_unitary_kak_decompose,S)(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 17: { JOIN(rm_unitary_local_factors,S) out; int32_t s=JOIN(rm_unitary_kron_factor,S)(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 18: { T out[1]; int32_t s=JOIN(rm_unitary_unitarity_defect,S)(d,u,nu,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 19: { JOIN(rm_unitary_complex,S) out; int32_t s=JOIN(rm_unitary_trace_overlap,S)(d,u,nu,v,nv,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 20: { T out[1]; int32_t s=JOIN(rm_unitary_process_fidelity,S)(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 21: { T out[1]; int32_t s=JOIN(rm_unitary_average_gate_fidelity,S)(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 22: { T out[1]; int32_t s=JOIN(rm_unitary_average_gate_infidelity,S)(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 23: { T out[1]; int32_t s=JOIN(rm_unitary_frobenius_distance,S)(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 24: { T out[1]; int32_t s=JOIN(rm_unitary_phase_invariant_distance,S)(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; } \
 case 25: { JOIN(rm_unitary_mat4,S) out; T phase; int32_t s=JOIN(rm_unitary_special_unitary,S)(&m,&out,&phase,detail); if(s==0) { memcpy(y,&out,sizeof out); y[32]=phase; } return s; } \
 default: return RM_UNITARY_UNKNOWN_ERROR; \
 } \
}
BINDINGS(,double)
BINDINGS(_f32,float)
*/
import "C"

import (
	"fmt"

	unitary "github.com/ricemath/ricemath-unitary-rust/go"
)

type result[T unitary.Float] struct {
	data  [64]T
	moves [31]int32
}

// run gives each call independent C outputs and error details. All pointers refer
// to scalar storage and remain valid only for this synchronous boundary call.
func run[T unitary.Float](fn int, a []T, d, nu, nv int) (result[T], error) {
	var r result[T]
	var detail C.rm_unitary_error_detail
	var moves [31]C.int32_t
	var status C.int32_t
	var zero T
	switch any(zero).(type) {
	case float32:
		input := make([]C.float, max(32, len(a)))
		var output [64]C.float
		for i, v := range a {
			input[i] = C.float(v)
		}
		status = C.call_f32(C.int(fn), &input[0], C.size_t(d), C.size_t(nu), C.size_t(nv), &output[0], &moves[0], &detail)
		for i, v := range output {
			r.data[i] = T(v)
		}
	default:
		input := make([]C.double, max(32, len(a)))
		var output [64]C.double
		for i, v := range a {
			input[i] = C.double(v)
		}
		status = C.call(C.int(fn), &input[0], C.size_t(d), C.size_t(nu), C.size_t(nv), &output[0], &moves[0], &detail)
		for i, v := range output {
			r.data[i] = T(v)
		}
	}
	for i, v := range moves {
		r.moves[i] = int32(v)
	}
	return r, statusError(fn, status, &detail)
}

func statusError(fn int, code C.int32_t, detail *C.rm_unitary_error_detail) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	// C positions include slice lengths; these map back to Rust argument names.
	inputs := [26][5]string{{"theta"}, {"theta"}, {"theta"}, {"theta", "phi", "lambda"}, {"a", "b", "c"}, {"a", "b"}, {"u"}, {"u"}, {"u"}, {"u"}, {"y"}, {"m"}, {"phases"}, {"u"}, {"u"}, {"c"}, {"u"}, {"u"}, {"d", "u", "u"}, {"d", "u", "u", "v", "v"}, {"d", "u", "u", "v", "v"}, {"d", "u", "u", "v", "v"}, {"d", "u", "u", "v", "v"}, {"d", "u", "u", "v", "v"}, {"d", "u", "u", "v", "v"}, {"u"}}
	name, position := C.GoString(&detail.field[0]), int(code)/256-1
	if fn >= 0 && fn < len(inputs) && position >= 0 && position < len(inputs[fn]) {
		name = inputs[fn][position]
	}
	// The detail preserves a more specific core field if one is supplied.
	if field := C.GoString(&detail.field[0]); field != "" {
		name = field
	}
	switch C.rm_unitary_error_kind(code) {
	case C.RM_UNITARY_INVALID_INPUT:
		return &unitary.InvalidInputError{Name: name, Reason: reason}
	case C.RM_UNITARY_NO_VALUE:
		return &unitary.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_unitary_error_kind_name(code)), int32(code), reason)
	}
}

func flat[T unitary.Float](z []unitary.Complex[T]) []T {
	a := make([]T, 2*len(z))
	for i, v := range z {
		a[2*i], a[2*i+1] = v.Re, v.Im
	}
	return a
}

func flat2[T unitary.Float](m unitary.Mat2[T]) []T { return append(flat(m[0][:]), flat(m[1][:])...) }

func flat4[T unitary.Float](m unitary.Mat4[T]) []T {
	return append(append(flat(m[0][:]), flat(m[1][:])...), append(flat(m[2][:]), flat(m[3][:])...)...)
}

func mat2[T unitary.Float](a []T) unitary.Mat2[T] {
	var m unitary.Mat2[T]
	for i := range m {
		for j := range m[i] {
			k := 4*i + 2*j
			m[i][j] = unitary.NewComplex(a[k], a[k+1])
		}
	}
	return m
}

func mat4[T unitary.Float](a []T) unitary.Mat4[T] {
	var m unitary.Mat4[T]
	for i := range m {
		for j := range m[i] {
			k := 8*i + 2*j
			m[i][j] = unitary.NewComplex(a[k], a[k+1])
		}
	}
	return m
}

func eigen[T unitary.Float](r result[T]) unitary.SymmetricEigen[T] {
	e := unitary.SymmetricEigen[T]{Phases: [4]T(r.data[:4])}
	for i := range e.O {
		copy(e.O[i][:], r.data[4+4*i:8+4*i])
	}
	return e
}

func chamber[T unitary.Float](r result[T]) unitary.ChamberReduction[T] {
	c := unitary.ChamberReduction[T]{Theta: [4]T(r.data[:4]), Raw: [3]T(r.data[4:7]), C: [3]T(r.data[7:10]), Count: int(r.moves[0])}
	for i := range c.Moves {
		kind, a, b := r.moves[1+3*i], int(r.moves[2+3*i]), r.moves[3+3*i]
		switch kind {
		case C.RM_UNITARY_MOVE_SHIFT:
			c.Moves[i] = unitary.NewChamberMoveShift(a, b)
		case C.RM_UNITARY_MOVE_SWAP:
			c.Moves[i] = unitary.NewChamberMoveSwap(a, int(b))
		case C.RM_UNITARY_MOVE_FLIP:
			c.Moves[i] = unitary.NewChamberMoveFlip(a, int(b))
		}
	}
	return c
}

// Rx calls the C float64 implementation of unitary.Rx; input rules and units are the same.
func Rx(theta float64) (unitary.Mat2[float64], error) {
	return decodeMat2(run(0, []float64{theta}, 0, 0, 0))
}

// RxF32 calls the C float32 implementation of unitary.Rx; input rules and units are the same.
func RxF32(theta float32) (unitary.Mat2[float32], error) {
	return decodeMat2(run(0, []float32{theta}, 0, 0, 0))
}

// Ry calls the C float64 implementation of unitary.Ry; input rules and units are the same.
func Ry(theta float64) (unitary.Mat2[float64], error) {
	return decodeMat2(run(1, []float64{theta}, 0, 0, 0))
}

// RyF32 calls the C float32 implementation of unitary.Ry; input rules and units are the same.
func RyF32(theta float32) (unitary.Mat2[float32], error) {
	return decodeMat2(run(1, []float32{theta}, 0, 0, 0))
}

// Rz calls the C float64 implementation of unitary.Rz; input rules and units are the same.
func Rz(theta float64) (unitary.Mat2[float64], error) {
	return decodeMat2(run(2, []float64{theta}, 0, 0, 0))
}

// RzF32 calls the C float32 implementation of unitary.Rz; input rules and units are the same.
func RzF32(theta float32) (unitary.Mat2[float32], error) {
	return decodeMat2(run(2, []float32{theta}, 0, 0, 0))
}

// U3 calls the C float64 implementation of unitary.U3; input rules and units are the same.
func U3(theta, phi, lambda float64) (unitary.Mat2[float64], error) {
	return decodeMat2(run(3, []float64{theta, phi, lambda}, 0, 0, 0))
}

// U3F32 calls the C float32 implementation of unitary.U3; input rules and units are the same.
func U3F32(theta, phi, lambda float32) (unitary.Mat2[float32], error) {
	return decodeMat2(run(3, []float32{theta, phi, lambda}, 0, 0, 0))
}

// CanonicalGate calls the C float64 implementation of unitary.CanonicalGate; input rules and units are the same.
func CanonicalGate(a, b, c float64) (unitary.Mat4[float64], error) {
	return decodeMat4(run(4, []float64{a, b, c}, 0, 0, 0))
}

// CanonicalGateF32 calls the C float32 implementation of unitary.CanonicalGate; input rules and units are the same.
func CanonicalGateF32(a, b, c float32) (unitary.Mat4[float32], error) {
	return decodeMat4(run(4, []float32{a, b, c}, 0, 0, 0))
}

// Kron calls the C float64 implementation of unitary.Kron; input rules and units are the same.
func Kron(a, b unitary.Mat2[float64]) (unitary.Mat4[float64], error) {
	return decodeMat4(run(5, append(flat2(a), flat2(b)...), 0, 0, 0))
}

// KronF32 calls the C float32 implementation of unitary.Kron; input rules and units are the same.
func KronF32(a, b unitary.Mat2[float32]) (unitary.Mat4[float32], error) {
	return decodeMat4(run(5, append(flat2(a), flat2(b)...), 0, 0, 0))
}

// ZyzAngles calls the C float64 implementation of unitary.ZyzAngles; input rules and units are the same.
func ZyzAngles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	return decodeEuler(run(6, flat2(u), 0, 0, 0))
}

// ZyzAnglesF32 calls the C float32 implementation of unitary.ZyzAngles; input rules and units are the same.
func ZyzAnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	return decodeEuler(run(6, flat2(u), 0, 0, 0))
}

// U3Angles calls the C float64 implementation of unitary.U3Angles; input rules and units are the same.
func U3Angles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	return decodeEuler(run(7, flat2(u), 0, 0, 0))
}

// U3AnglesF32 calls the C float32 implementation of unitary.U3Angles; input rules and units are the same.
func U3AnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	return decodeEuler(run(7, flat2(u), 0, 0, 0))
}

// ZxzAngles calls the C float64 implementation of unitary.ZxzAngles; input rules and units are the same.
func ZxzAngles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	return decodeEuler(run(8, flat2(u), 0, 0, 0))
}

// ZxzAnglesF32 calls the C float32 implementation of unitary.ZxzAngles; input rules and units are the same.
func ZxzAnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	return decodeEuler(run(8, flat2(u), 0, 0, 0))
}

// MagicBasis calls the C float64 implementation of unitary.MagicBasis; input rules and units are the same.
func MagicBasis(u unitary.Mat4[float64]) (unitary.Mat4[float64], error) {
	return decodeMat4(run(9, flat4(u), 0, 0, 0))
}

// MagicBasisF32 calls the C float32 implementation of unitary.MagicBasis; input rules and units are the same.
func MagicBasisF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], error) {
	return decodeMat4(run(9, flat4(u), 0, 0, 0))
}

// FromMagicBasis calls the C float64 implementation of unitary.FromMagicBasis; input rules and units are the same.
func FromMagicBasis(u unitary.Mat4[float64]) (unitary.Mat4[float64], error) {
	return decodeMat4(run(10, flat4(u), 0, 0, 0))
}

// FromMagicBasisF32 calls the C float32 implementation of unitary.FromMagicBasis; input rules and units are the same.
func FromMagicBasisF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], error) {
	return decodeMat4(run(10, flat4(u), 0, 0, 0))
}

// SymmetricUnitaryEigen calls the C float64 implementation of unitary.SymmetricUnitaryEigen; input rules and units are the same.
func SymmetricUnitaryEigen(u unitary.Mat4[float64]) (unitary.SymmetricEigen[float64], error) {
	return decodeEigen(run(11, flat4(u), 0, 0, 0))
}

// SymmetricUnitaryEigenF32 calls the C float32 implementation of unitary.SymmetricUnitaryEigen; input rules and units are the same.
func SymmetricUnitaryEigenF32(u unitary.Mat4[float32]) (unitary.SymmetricEigen[float32], error) {
	return decodeEigen(run(11, flat4(u), 0, 0, 0))
}

// WeylChamber calls the C float64 implementation of unitary.WeylChamber; input rules and units are the same.
func WeylChamber(phases [4]float64) (unitary.ChamberReduction[float64], error) {
	return decodeChamber(run(12, phases[:], 0, 0, 0))
}

// WeylChamberF32 calls the C float32 implementation of unitary.WeylChamber; input rules and units are the same.
func WeylChamberF32(phases [4]float32) (unitary.ChamberReduction[float32], error) {
	return decodeChamber(run(12, phases[:], 0, 0, 0))
}

// WeylCoordinates calls the C float64 implementation of unitary.WeylCoordinates; input rules and units are the same.
func WeylCoordinates(u unitary.Mat4[float64]) ([3]float64, error) {
	return decodeTriple(run(13, flat4(u), 0, 0, 0))
}

// WeylCoordinatesF32 calls the C float32 implementation of unitary.WeylCoordinates; input rules and units are the same.
func WeylCoordinatesF32(u unitary.Mat4[float32]) ([3]float32, error) {
	return decodeTriple(run(13, flat4(u), 0, 0, 0))
}

// MakhlinInvariants calls the C float64 implementation of unitary.MakhlinInvariants; input rules and units are the same.
func MakhlinInvariants(u unitary.Mat4[float64]) ([3]float64, error) {
	return decodeTriple(run(14, flat4(u), 0, 0, 0))
}

// MakhlinInvariantsF32 calls the C float32 implementation of unitary.MakhlinInvariants; input rules and units are the same.
func MakhlinInvariantsF32(u unitary.Mat4[float32]) ([3]float32, error) {
	return decodeTriple(run(14, flat4(u), 0, 0, 0))
}

// MakhlinFromWeyl calls the C float64 implementation of unitary.MakhlinFromWeyl; input rules and units are the same.
func MakhlinFromWeyl(c [3]float64) ([3]float64, error) { return decodeTriple(run(15, c[:], 0, 0, 0)) }

// MakhlinFromWeylF32 calls the C float32 implementation of unitary.MakhlinFromWeyl; input rules and units are the same.
func MakhlinFromWeylF32(c [3]float32) ([3]float32, error) {
	return decodeTriple(run(15, c[:], 0, 0, 0))
}

// KakDecompose calls the C float64 implementation of unitary.KakDecompose; input rules and units are the same.
func KakDecompose(u unitary.Mat4[float64]) (unitary.KakDecomposition[float64], error) {
	return decodeKak(run(16, flat4(u), 0, 0, 0))
}

// KakDecomposeF32 calls the C float32 implementation of unitary.KakDecompose; input rules and units are the same.
func KakDecomposeF32(u unitary.Mat4[float32]) (unitary.KakDecomposition[float32], error) {
	return decodeKak(run(16, flat4(u), 0, 0, 0))
}

// KronFactor calls the C float64 implementation of unitary.KronFactor; input rules and units are the same.
func KronFactor(u unitary.Mat4[float64]) (unitary.LocalFactors[float64], error) {
	return decodeLocal(run(17, flat4(u), 0, 0, 0))
}

// KronFactorF32 calls the C float32 implementation of unitary.KronFactor; input rules and units are the same.
func KronFactorF32(u unitary.Mat4[float32]) (unitary.LocalFactors[float32], error) {
	return decodeLocal(run(17, flat4(u), 0, 0, 0))
}

// UnitarityDefect calls the C float64 implementation of unitary.UnitarityDefect; input rules and units are the same.
func UnitarityDefect(d int, u []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(18, flat(u), d, len(u), 0))
}

// UnitarityDefectF32 calls the C float32 implementation of unitary.UnitarityDefect; input rules and units are the same.
func UnitarityDefectF32(d int, u []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(18, flat(u), d, len(u), 0))
}

// TraceOverlap calls the C float64 implementation of unitary.TraceOverlap; input rules and units are the same.
func TraceOverlap(d int, u, v []unitary.Complex[float64]) (unitary.Complex[float64], error) {
	return decodeComplex(run(19, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// TraceOverlapF32 calls the C float32 implementation of unitary.TraceOverlap; input rules and units are the same.
func TraceOverlapF32(d int, u, v []unitary.Complex[float32]) (unitary.Complex[float32], error) {
	return decodeComplex(run(19, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// ProcessFidelity calls the C float64 implementation of unitary.ProcessFidelity; input rules and units are the same.
func ProcessFidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(20, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// ProcessFidelityF32 calls the C float32 implementation of unitary.ProcessFidelity; input rules and units are the same.
func ProcessFidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(20, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// AverageGateFidelity calls the C float64 implementation of unitary.AverageGateFidelity; input rules and units are the same.
func AverageGateFidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(21, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// AverageGateFidelityF32 calls the C float32 implementation of unitary.AverageGateFidelity; input rules and units are the same.
func AverageGateFidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(21, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// AverageGateInfidelity calls the C float64 implementation of unitary.AverageGateInfidelity; input rules and units are the same.
func AverageGateInfidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(22, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// AverageGateInfidelityF32 calls the C float32 implementation of unitary.AverageGateInfidelity; input rules and units are the same.
func AverageGateInfidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(22, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// FrobeniusDistance calls the C float64 implementation of unitary.FrobeniusDistance; input rules and units are the same.
func FrobeniusDistance(d int, u, v []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(23, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// FrobeniusDistanceF32 calls the C float32 implementation of unitary.FrobeniusDistance; input rules and units are the same.
func FrobeniusDistanceF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(23, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// PhaseInvariantDistance calls the C float64 implementation of unitary.PhaseInvariantDistance; input rules and units are the same.
func PhaseInvariantDistance(d int, u, v []unitary.Complex[float64]) (float64, error) {
	return decodeScalar(run(24, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// PhaseInvariantDistanceF32 calls the C float32 implementation of unitary.PhaseInvariantDistance; input rules and units are the same.
func PhaseInvariantDistanceF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	return decodeScalar(run(24, append(flat(u), flat(v)...), d, len(u), len(v)))
}

// SpecialUnitary calls the C float64 implementation of unitary.SpecialUnitary; input rules and units are the same.
func SpecialUnitary(u unitary.Mat4[float64]) (unitary.Mat4[float64], float64, error) {
	return decodeSpecial(run(25, flat4(u), 0, 0, 0))
}

// SpecialUnitaryF32 calls the C float32 implementation of unitary.SpecialUnitary; input rules and units are the same.
func SpecialUnitaryF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], float32, error) {
	return decodeSpecial(run(25, flat4(u), 0, 0, 0))
}

func decodeMat2[T unitary.Float](r result[T], err error) (unitary.Mat2[T], error) {
	return mat2(r.data[:]), err
}

func decodeMat4[T unitary.Float](r result[T], err error) (unitary.Mat4[T], error) {
	return mat4(r.data[:]), err
}

func decodeEuler[T unitary.Float](r result[T], err error) (unitary.EulerAngles[T], error) {
	return unitary.EulerAngles[T]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, err
}

func decodeEigen[T unitary.Float](r result[T], err error) (unitary.SymmetricEigen[T], error) {
	return eigen(r), err
}

func decodeChamber[T unitary.Float](r result[T], err error) (unitary.ChamberReduction[T], error) {
	return chamber(r), err
}

func decodeTriple[T unitary.Float](r result[T], err error) ([3]T, error) {
	return [3]T(r.data[:3]), err
}

func decodeKak[T unitary.Float](r result[T], err error) (unitary.KakDecomposition[T], error) {
	return unitary.KakDecomposition[T]{Phase: r.data[0], A0: mat2(r.data[1:9]), A1: mat2(r.data[9:17]), C: [3]T(r.data[17:20]), B0: mat2(r.data[20:28]), B1: mat2(r.data[28:36])}, err
}

func decodeLocal[T unitary.Float](r result[T], err error) (unitary.LocalFactors[T], error) {
	return unitary.LocalFactors[T]{Phase: r.data[0], A: mat2(r.data[1:9]), B: mat2(r.data[9:17])}, err
}
func decodeScalar[T unitary.Float](r result[T], err error) (T, error) { return r.data[0], err }
func decodeComplex[T unitary.Float](r result[T], err error) (unitary.Complex[T], error) {
	return unitary.NewComplex(r.data[0], r.data[1]), err
}

func decodeSpecial[T unitary.Float](r result[T], err error) (unitary.Mat4[T], T, error) {
	return mat4(r.data[:]), r.data[32], err
}
