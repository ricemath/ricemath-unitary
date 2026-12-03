//go:build cgo

package unitarycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_unitary_capi.a -ldl -lpthread -lm
#include "ricemath_unitary.h"
#include <string.h>
// Scalar buffers are copied into aligned C structs, never reinterpreted as Go structs.
static int32_t call(int fn, const double *a, size_t d, size_t nu, size_t nv, double *y, int32_t *moves, rm_unitary_error_detail *detail) {
 rm_unitary_mat4 m; rm_unitary_mat2 u2,v2; rm_unitary_complex u[256]={0},v[256]={0};
 memcpy(&m,a,sizeof m); memcpy(&u2,a,sizeof u2); memcpy(&v2,a+8,sizeof v2);
 if(nu<=256) memcpy(u,a,nu*sizeof *u); if(nv<=256) memcpy(v,a+2*nu,nv*sizeof *v);
 switch(fn) {
 case 0: { rm_unitary_mat2 out; int32_t s=rm_unitary_rx(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 1: { rm_unitary_mat2 out; int32_t s=rm_unitary_ry(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 2: { rm_unitary_mat2 out; int32_t s=rm_unitary_rz(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 3: { rm_unitary_mat2 out; int32_t s=rm_unitary_u3(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 4: { rm_unitary_mat4 out; int32_t s=rm_unitary_canonical_gate(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 5: { rm_unitary_mat4 out; int32_t s=rm_unitary_kron(&u2,&v2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 6: { rm_unitary_euler_angles out; int32_t s=rm_unitary_zyz_angles(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 7: { rm_unitary_euler_angles out; int32_t s=rm_unitary_u3_angles(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 8: { rm_unitary_euler_angles out; int32_t s=rm_unitary_zxz_angles(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 9: { rm_unitary_mat4 out; int32_t s=rm_unitary_magic_basis(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 10: { rm_unitary_mat4 out; int32_t s=rm_unitary_from_magic_basis(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 11: { rm_unitary_symmetric_eigen out; int32_t s=rm_unitary_symmetric_unitary_eigen(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 12: { rm_unitary_chamber_reduction out; int32_t s=rm_unitary_weyl_chamber(a,&out,detail); if(s==0) { memcpy(y,out.theta,4*sizeof *y); memcpy(y+4,out.raw,3*sizeof *y); memcpy(y+7,out.c,3*sizeof *y); moves[0]=(int32_t)out.count; for(int i=0;i<10;i++){ moves[1+3*i]=out.moves[i].kind; moves[2+3*i]=out.moves[i].a; moves[3+3*i]=out.moves[i].b; } } return s; }
 case 13: { double out[3]; int32_t s=rm_unitary_weyl_coordinates(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 14: { double out[3]; int32_t s=rm_unitary_makhlin_invariants(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 15: { double out[3]; int32_t s=rm_unitary_makhlin_from_weyl(a,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 16: { rm_unitary_kak_decomposition out; int32_t s=rm_unitary_kak_decompose(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 17: { rm_unitary_local_factors out; int32_t s=rm_unitary_kron_factor(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 18: { double out[1]; int32_t s=rm_unitary_unitarity_defect(d,u,nu,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 19: { rm_unitary_complex out; int32_t s=rm_unitary_trace_overlap(d,u,nu,v,nv,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 20: { double out[1]; int32_t s=rm_unitary_process_fidelity(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 21: { double out[1]; int32_t s=rm_unitary_average_gate_fidelity(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 22: { double out[1]; int32_t s=rm_unitary_average_gate_infidelity(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 23: { double out[1]; int32_t s=rm_unitary_frobenius_distance(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 24: { double out[1]; int32_t s=rm_unitary_phase_invariant_distance(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 25: { rm_unitary_mat4 out; double phase; int32_t s=rm_unitary_special_unitary(&m,&out,&phase,detail); if(s==0) { memcpy(y,&out,sizeof out); y[32]=phase; } return s; }
 default: return RM_UNITARY_UNKNOWN_ERROR;
 }
}
static int32_t call_f32(int fn, const float *a, size_t d, size_t nu, size_t nv, float *y, int32_t *moves, rm_unitary_error_detail *detail) {
 rm_unitary_mat4_f32 m; rm_unitary_mat2_f32 u2,v2; rm_unitary_complex_f32 u[256]={0},v[256]={0};
 memcpy(&m,a,sizeof m); memcpy(&u2,a,sizeof u2); memcpy(&v2,a+8,sizeof v2);
 if(nu<=256) memcpy(u,a,nu*sizeof *u); if(nv<=256) memcpy(v,a+2*nu,nv*sizeof *v);
 switch(fn) {
 case 0: { rm_unitary_mat2_f32 out; int32_t s=rm_unitary_rx_f32(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 1: { rm_unitary_mat2_f32 out; int32_t s=rm_unitary_ry_f32(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 2: { rm_unitary_mat2_f32 out; int32_t s=rm_unitary_rz_f32(a[0],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 3: { rm_unitary_mat2_f32 out; int32_t s=rm_unitary_u3_f32(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 4: { rm_unitary_mat4_f32 out; int32_t s=rm_unitary_canonical_gate_f32(a[0],a[1],a[2],&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 5: { rm_unitary_mat4_f32 out; int32_t s=rm_unitary_kron_f32(&u2,&v2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 6: { rm_unitary_euler_angles_f32 out; int32_t s=rm_unitary_zyz_angles_f32(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 7: { rm_unitary_euler_angles_f32 out; int32_t s=rm_unitary_u3_angles_f32(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 8: { rm_unitary_euler_angles_f32 out; int32_t s=rm_unitary_zxz_angles_f32(&u2,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 9: { rm_unitary_mat4_f32 out; int32_t s=rm_unitary_magic_basis_f32(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 10: { rm_unitary_mat4_f32 out; int32_t s=rm_unitary_from_magic_basis_f32(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 11: { rm_unitary_symmetric_eigen_f32 out; int32_t s=rm_unitary_symmetric_unitary_eigen_f32(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 12: { rm_unitary_chamber_reduction_f32 out; int32_t s=rm_unitary_weyl_chamber_f32(a,&out,detail); if(s==0) { memcpy(y,out.theta,4*sizeof *y); memcpy(y+4,out.raw,3*sizeof *y); memcpy(y+7,out.c,3*sizeof *y); moves[0]=(int32_t)out.count; for(int i=0;i<10;i++){ moves[1+3*i]=out.moves[i].kind; moves[2+3*i]=out.moves[i].a; moves[3+3*i]=out.moves[i].b; } } return s; }
 case 13: { float out[3]; int32_t s=rm_unitary_weyl_coordinates_f32(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 14: { float out[3]; int32_t s=rm_unitary_makhlin_invariants_f32(&m,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 15: { float out[3]; int32_t s=rm_unitary_makhlin_from_weyl_f32(a,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 16: { rm_unitary_kak_decomposition_f32 out; int32_t s=rm_unitary_kak_decompose_f32(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 17: { rm_unitary_local_factors_f32 out; int32_t s=rm_unitary_kron_factor_f32(&m,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 18: { float out[1]; int32_t s=rm_unitary_unitarity_defect_f32(d,u,nu,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 19: { rm_unitary_complex_f32 out; int32_t s=rm_unitary_trace_overlap_f32(d,u,nu,v,nv,&out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 20: { float out[1]; int32_t s=rm_unitary_process_fidelity_f32(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 21: { float out[1]; int32_t s=rm_unitary_average_gate_fidelity_f32(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 22: { float out[1]; int32_t s=rm_unitary_average_gate_infidelity_f32(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 23: { float out[1]; int32_t s=rm_unitary_frobenius_distance_f32(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 24: { float out[1]; int32_t s=rm_unitary_phase_invariant_distance_f32(d,u,nu,v,nv,out,detail); if(s==0) { memcpy(y,&out,sizeof out); } return s; }
 case 25: { rm_unitary_mat4_f32 out; float phase; int32_t s=rm_unitary_special_unitary_f32(&m,&out,&phase,detail); if(s==0) { memcpy(y,&out,sizeof out); y[32]=phase; } return s; }
 default: return RM_UNITARY_UNKNOWN_ERROR;
 }
}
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
	return r, statusError(status, &detail)
}

func statusError(code C.int32_t, detail *C.rm_unitary_error_detail) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_unitary_error_kind(code) {
	case C.RM_UNITARY_INVALID_INPUT:
		return &unitary.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: reason}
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
	a := make([]T, 0, 32)
	for _, row := range m {
		a = append(a, flat(row[:])...)
	}
	return a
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
	r, e := run(0, []float64{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// RxF32 calls the C float32 implementation of unitary.Rx; input rules and units are the same.
func RxF32(theta float32) (unitary.Mat2[float32], error) {
	r, e := run(0, []float32{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// Ry calls the C float64 implementation of unitary.Ry; input rules and units are the same.
func Ry(theta float64) (unitary.Mat2[float64], error) {
	r, e := run(1, []float64{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// RyF32 calls the C float32 implementation of unitary.Ry; input rules and units are the same.
func RyF32(theta float32) (unitary.Mat2[float32], error) {
	r, e := run(1, []float32{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// Rz calls the C float64 implementation of unitary.Rz; input rules and units are the same.
func Rz(theta float64) (unitary.Mat2[float64], error) {
	r, e := run(2, []float64{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// RzF32 calls the C float32 implementation of unitary.Rz; input rules and units are the same.
func RzF32(theta float32) (unitary.Mat2[float32], error) {
	r, e := run(2, []float32{theta}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// U3 calls the C float64 implementation of unitary.U3; input rules and units are the same.
func U3(theta, phi, lambda float64) (unitary.Mat2[float64], error) {
	r, e := run(3, []float64{theta, phi, lambda}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// U3F32 calls the C float32 implementation of unitary.U3; input rules and units are the same.
func U3F32(theta, phi, lambda float32) (unitary.Mat2[float32], error) {
	r, e := run(3, []float32{theta, phi, lambda}, 0, 0, 0)
	return mat2(r.data[:]), e
}

// CanonicalGate calls the C float64 implementation of unitary.CanonicalGate; input rules and units are the same.
func CanonicalGate(a, b, c float64) (unitary.Mat4[float64], error) {
	r, e := run(4, []float64{a, b, c}, 0, 0, 0)
	return mat4(r.data[:]), e
}

// CanonicalGateF32 calls the C float32 implementation of unitary.CanonicalGate; input rules and units are the same.
func CanonicalGateF32(a, b, c float32) (unitary.Mat4[float32], error) {
	r, e := run(4, []float32{a, b, c}, 0, 0, 0)
	return mat4(r.data[:]), e
}

// Kron calls the C float64 implementation of unitary.Kron; input rules and units are the same.
func Kron(a, b unitary.Mat2[float64]) (unitary.Mat4[float64], error) {
	r, e := run(5, append(flat2(a), flat2(b)...), 0, 0, 0)
	return mat4(r.data[:]), e
}

// KronF32 calls the C float32 implementation of unitary.Kron; input rules and units are the same.
func KronF32(a, b unitary.Mat2[float32]) (unitary.Mat4[float32], error) {
	r, e := run(5, append(flat2(a), flat2(b)...), 0, 0, 0)
	return mat4(r.data[:]), e
}

// ZyzAngles calls the C float64 implementation of unitary.ZyzAngles; input rules and units are the same.
func ZyzAngles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	r, e := run(6, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float64]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// ZyzAnglesF32 calls the C float32 implementation of unitary.ZyzAngles; input rules and units are the same.
func ZyzAnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	r, e := run(6, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float32]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// U3Angles calls the C float64 implementation of unitary.U3Angles; input rules and units are the same.
func U3Angles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	r, e := run(7, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float64]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// U3AnglesF32 calls the C float32 implementation of unitary.U3Angles; input rules and units are the same.
func U3AnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	r, e := run(7, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float32]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// ZxzAngles calls the C float64 implementation of unitary.ZxzAngles; input rules and units are the same.
func ZxzAngles(u unitary.Mat2[float64]) (unitary.EulerAngles[float64], error) {
	r, e := run(8, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float64]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// ZxzAnglesF32 calls the C float32 implementation of unitary.ZxzAngles; input rules and units are the same.
func ZxzAnglesF32(u unitary.Mat2[float32]) (unitary.EulerAngles[float32], error) {
	r, e := run(8, flat2(u), 0, 0, 0)
	return unitary.EulerAngles[float32]{Theta: r.data[0], Phi: r.data[1], Lambda: r.data[2], Phase: r.data[3]}, e
}

// MagicBasis calls the C float64 implementation of unitary.MagicBasis; input rules and units are the same.
func MagicBasis(u unitary.Mat4[float64]) (unitary.Mat4[float64], error) {
	r, e := run(9, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), e
}

// MagicBasisF32 calls the C float32 implementation of unitary.MagicBasis; input rules and units are the same.
func MagicBasisF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], error) {
	r, e := run(9, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), e
}

// FromMagicBasis calls the C float64 implementation of unitary.FromMagicBasis; input rules and units are the same.
func FromMagicBasis(u unitary.Mat4[float64]) (unitary.Mat4[float64], error) {
	r, e := run(10, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), e
}

// FromMagicBasisF32 calls the C float32 implementation of unitary.FromMagicBasis; input rules and units are the same.
func FromMagicBasisF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], error) {
	r, e := run(10, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), e
}

// SymmetricUnitaryEigen calls the C float64 implementation of unitary.SymmetricUnitaryEigen; input rules and units are the same.
func SymmetricUnitaryEigen(u unitary.Mat4[float64]) (unitary.SymmetricEigen[float64], error) {
	r, e := run(11, flat4(u), 0, 0, 0)
	return eigen(r), e
}

// SymmetricUnitaryEigenF32 calls the C float32 implementation of unitary.SymmetricUnitaryEigen; input rules and units are the same.
func SymmetricUnitaryEigenF32(u unitary.Mat4[float32]) (unitary.SymmetricEigen[float32], error) {
	r, e := run(11, flat4(u), 0, 0, 0)
	return eigen(r), e
}

// WeylChamber calls the C float64 implementation of unitary.WeylChamber; input rules and units are the same.
func WeylChamber(phases [4]float64) (unitary.ChamberReduction[float64], error) {
	r, e := run(12, phases[:], 0, 0, 0)
	return chamber(r), e
}

// WeylChamberF32 calls the C float32 implementation of unitary.WeylChamber; input rules and units are the same.
func WeylChamberF32(phases [4]float32) (unitary.ChamberReduction[float32], error) {
	r, e := run(12, phases[:], 0, 0, 0)
	return chamber(r), e
}

// WeylCoordinates calls the C float64 implementation of unitary.WeylCoordinates; input rules and units are the same.
func WeylCoordinates(u unitary.Mat4[float64]) ([3]float64, error) {
	r, e := run(13, flat4(u), 0, 0, 0)
	return [3]float64(r.data[:3]), e
}

// WeylCoordinatesF32 calls the C float32 implementation of unitary.WeylCoordinates; input rules and units are the same.
func WeylCoordinatesF32(u unitary.Mat4[float32]) ([3]float32, error) {
	r, e := run(13, flat4(u), 0, 0, 0)
	return [3]float32(r.data[:3]), e
}

// MakhlinInvariants calls the C float64 implementation of unitary.MakhlinInvariants; input rules and units are the same.
func MakhlinInvariants(u unitary.Mat4[float64]) ([3]float64, error) {
	r, e := run(14, flat4(u), 0, 0, 0)
	return [3]float64(r.data[:3]), e
}

// MakhlinInvariantsF32 calls the C float32 implementation of unitary.MakhlinInvariants; input rules and units are the same.
func MakhlinInvariantsF32(u unitary.Mat4[float32]) ([3]float32, error) {
	r, e := run(14, flat4(u), 0, 0, 0)
	return [3]float32(r.data[:3]), e
}

// MakhlinFromWeyl calls the C float64 implementation of unitary.MakhlinFromWeyl; input rules and units are the same.
func MakhlinFromWeyl(c [3]float64) ([3]float64, error) {
	r, e := run(15, c[:], 0, 0, 0)
	return [3]float64(r.data[:3]), e
}

// MakhlinFromWeylF32 calls the C float32 implementation of unitary.MakhlinFromWeyl; input rules and units are the same.
func MakhlinFromWeylF32(c [3]float32) ([3]float32, error) {
	r, e := run(15, c[:], 0, 0, 0)
	return [3]float32(r.data[:3]), e
}

// KakDecompose calls the C float64 implementation of unitary.KakDecompose; input rules and units are the same.
func KakDecompose(u unitary.Mat4[float64]) (unitary.KakDecomposition[float64], error) {
	r, e := run(16, flat4(u), 0, 0, 0)
	return unitary.KakDecomposition[float64]{Phase: r.data[0], A0: mat2(r.data[1:9]), A1: mat2(r.data[9:17]), C: [3]float64(r.data[17:20]), B0: mat2(r.data[20:28]), B1: mat2(r.data[28:36])}, e
}

// KakDecomposeF32 calls the C float32 implementation of unitary.KakDecompose; input rules and units are the same.
func KakDecomposeF32(u unitary.Mat4[float32]) (unitary.KakDecomposition[float32], error) {
	r, e := run(16, flat4(u), 0, 0, 0)
	return unitary.KakDecomposition[float32]{Phase: r.data[0], A0: mat2(r.data[1:9]), A1: mat2(r.data[9:17]), C: [3]float32(r.data[17:20]), B0: mat2(r.data[20:28]), B1: mat2(r.data[28:36])}, e
}

// KronFactor calls the C float64 implementation of unitary.KronFactor; input rules and units are the same.
func KronFactor(u unitary.Mat4[float64]) (unitary.LocalFactors[float64], error) {
	r, e := run(17, flat4(u), 0, 0, 0)
	return unitary.LocalFactors[float64]{Phase: r.data[0], A: mat2(r.data[1:9]), B: mat2(r.data[9:17])}, e
}

// KronFactorF32 calls the C float32 implementation of unitary.KronFactor; input rules and units are the same.
func KronFactorF32(u unitary.Mat4[float32]) (unitary.LocalFactors[float32], error) {
	r, e := run(17, flat4(u), 0, 0, 0)
	return unitary.LocalFactors[float32]{Phase: r.data[0], A: mat2(r.data[1:9]), B: mat2(r.data[9:17])}, e
}

// UnitarityDefect calls the C float64 implementation of unitary.UnitarityDefect; input rules and units are the same.
func UnitarityDefect(d int, u []unitary.Complex[float64]) (float64, error) {
	r, e := run(18, flat(u), d, len(u), 0)
	return r.data[0], e
}

// UnitarityDefectF32 calls the C float32 implementation of unitary.UnitarityDefect; input rules and units are the same.
func UnitarityDefectF32(d int, u []unitary.Complex[float32]) (float32, error) {
	r, e := run(18, flat(u), d, len(u), 0)
	return r.data[0], e
}

// TraceOverlap calls the C float64 implementation of unitary.TraceOverlap; input rules and units are the same.
func TraceOverlap(d int, u, v []unitary.Complex[float64]) (unitary.Complex[float64], error) {
	r, e := run(19, append(flat(u), flat(v)...), d, len(u), len(v))
	return unitary.NewComplex(r.data[0], r.data[1]), e
}

// TraceOverlapF32 calls the C float32 implementation of unitary.TraceOverlap; input rules and units are the same.
func TraceOverlapF32(d int, u, v []unitary.Complex[float32]) (unitary.Complex[float32], error) {
	r, e := run(19, append(flat(u), flat(v)...), d, len(u), len(v))
	return unitary.NewComplex(r.data[0], r.data[1]), e
}

// ProcessFidelity calls the C float64 implementation of unitary.ProcessFidelity; input rules and units are the same.
func ProcessFidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	r, e := run(20, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// ProcessFidelityF32 calls the C float32 implementation of unitary.ProcessFidelity; input rules and units are the same.
func ProcessFidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	r, e := run(20, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// AverageGateFidelity calls the C float64 implementation of unitary.AverageGateFidelity; input rules and units are the same.
func AverageGateFidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	r, e := run(21, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// AverageGateFidelityF32 calls the C float32 implementation of unitary.AverageGateFidelity; input rules and units are the same.
func AverageGateFidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	r, e := run(21, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// AverageGateInfidelity calls the C float64 implementation of unitary.AverageGateInfidelity; input rules and units are the same.
func AverageGateInfidelity(d int, u, v []unitary.Complex[float64]) (float64, error) {
	r, e := run(22, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// AverageGateInfidelityF32 calls the C float32 implementation of unitary.AverageGateInfidelity; input rules and units are the same.
func AverageGateInfidelityF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	r, e := run(22, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// FrobeniusDistance calls the C float64 implementation of unitary.FrobeniusDistance; input rules and units are the same.
func FrobeniusDistance(d int, u, v []unitary.Complex[float64]) (float64, error) {
	r, e := run(23, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// FrobeniusDistanceF32 calls the C float32 implementation of unitary.FrobeniusDistance; input rules and units are the same.
func FrobeniusDistanceF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	r, e := run(23, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// PhaseInvariantDistance calls the C float64 implementation of unitary.PhaseInvariantDistance; input rules and units are the same.
func PhaseInvariantDistance(d int, u, v []unitary.Complex[float64]) (float64, error) {
	r, e := run(24, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// PhaseInvariantDistanceF32 calls the C float32 implementation of unitary.PhaseInvariantDistance; input rules and units are the same.
func PhaseInvariantDistanceF32(d int, u, v []unitary.Complex[float32]) (float32, error) {
	r, e := run(24, append(flat(u), flat(v)...), d, len(u), len(v))
	return r.data[0], e
}

// SpecialUnitary calls the C float64 implementation of unitary.SpecialUnitary; input rules and units are the same.
func SpecialUnitary(u unitary.Mat4[float64]) (unitary.Mat4[float64], float64, error) {
	r, e := run(25, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), r.data[32], e
}

// SpecialUnitaryF32 calls the C float32 implementation of unitary.SpecialUnitary; input rules and units are the same.
func SpecialUnitaryF32(u unitary.Mat4[float32]) (unitary.Mat4[float32], float32, error) {
	r, e := run(25, flat4(u), 0, 0, 0)
	return mat4(r.data[:]), r.data[32], e
}
