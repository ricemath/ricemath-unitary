/* .Call wrappers for the ricemath-unitary C library (header: ricemath_unitary.h).
 * The library is loaded when first used (dlopen), from the file named by the environment
 * variable RICEMATH_UNITARY_LIB or from the default library name. Every call returns a list:
 * the status, the result numbers, and the detail field and reason. No C failure stops R. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <dlfcn.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_unitary.h"

enum sig { S1, S2, S3, P1, P2, P1T, P2T, P1O2, D1, D2, PL };
enum outk { O_M2, O_M4, O_E4, O_EIG, O_LOC, O_KAK, O_SC, O_C3, O_C4, O_CX, O_I32, O_U32, O_CH };

typedef struct {
  const char *name;
  int sig;
  int n1;
  int n2;
  int out;
} rmu_entry;

/* Count of real numbers of each result kind. */
static const int out_count[] = {8, 32, 4, 20, 17, 36, 1, 3, 4, 2, 0, 0, 0};

static const rmu_entry table[] = {
    {"rx", S1, 0, 0, O_M2},
    {"ry", S1, 0, 0, O_M2},
    {"rz", S1, 0, 0, O_M2},
    {"u3", S3, 0, 0, O_M2},
    {"canonical_gate", S3, 0, 0, O_M4},
    {"rxx", S1, 0, 0, O_M4},
    {"ryy", S1, 0, 0, O_M4},
    {"rzz", S1, 0, 0, O_M4},
    {"cphase", S1, 0, 0, O_M4},
    {"fsim", S2, 0, 0, O_M4},
    {"kron", P2, 8, 8, O_M4},
    {"controlled", P1, 8, 0, O_M4},
    {"zyz_angles", P1, 8, 0, O_E4},
    {"u3_angles", P1, 8, 0, O_E4},
    {"zxz_angles", P1, 8, 0, O_E4},
    {"xyx_angles", P1, 8, 0, O_E4},
    {"xzx_angles", P1, 8, 0, O_E4},
    {"yzy_angles", P1, 8, 0, O_E4},
    {"zsx_angles", P1, 8, 0, O_E4},
    {"psx_angles", P1, 8, 0, O_E4},
    {"magic_basis", P1, 32, 0, O_M4},
    {"from_magic_basis", P1, 32, 0, O_M4},
    {"synthesize", P1, 32, 0, O_M4},
    {"symmetric_unitary_eigen", P1, 32, 0, O_EIG},
    {"weyl_chamber", P1, 4, 0, O_CH},
    {"weyl_coordinates", P1, 32, 0, O_C3},
    {"makhlin_invariants", P1, 32, 0, O_C3},
    {"mirror_weyl_coordinates", P1, 32, 0, O_C3},
    {"makhlin_from_weyl", P1, 3, 0, O_C3},
    {"three_cnot_angles", P1, 3, 0, O_C3},
    {"mirror_from_weyl", P1, 3, 0, O_C3},
    {"three_cnot_circuit", P1, 3, 0, O_M4},
    {"kak_decompose", P1, 32, 0, O_KAK},
    {"kron_factor", P1, 32, 0, O_LOC},
    {"entangling_power", P1, 32, 0, O_SC},
    {"operator_entanglement", P1, 32, 0, O_SC},
    {"entangling_power_from_weyl", P1, 3, 0, O_SC},
    {"operator_entanglement_from_weyl", P1, 3, 0, O_SC},
    {"operator_schmidt_from_weyl", P1, 3, 0, O_C4},
    {"is_perfect_entangler", P1, 3, 0, O_I32},
    {"diamond_distance_one_qubit", P2, 8, 8, O_SC},
    {"canonical_overlap", P2, 3, 3, O_CX},
    {"canonical_process_fidelity", P2, 3, 3, O_SC},
    {"canonical_average_gate_infidelity", P2, 3, 3, O_SC},
    {"locally_equivalent", P2T, 32, 32, O_I32},
    {"cnot_count_from_weyl", P1T, 3, 0, O_U32},
    {"cnot_count", P1T, 32, 0, O_U32},
    {"special_unitary", P1O2, 32, 0, O_M4},
    {"unitarity_defect", D1, 0, 0, O_SC},
    {"trace_overlap", D2, 0, 0, O_CX},
    {"process_fidelity", D2, 0, 0, O_SC},
    {"average_gate_fidelity", D2, 0, 0, O_SC},
    {"average_gate_infidelity", D2, 0, 0, O_SC},
    {"frobenius_distance", D2, 0, 0, O_SC},
    {"phase_invariant_distance", D2, 0, 0, O_SC},
    {"diamond_distance_from_phases", PL, 0, 0, O_SC},
};

static void *lib_handle = NULL;

static void open_library(const char *path) {
  void *h = NULL;
  if (lib_handle != NULL) {
    return;
  }
  if (path != NULL && path[0] != '\0') {
    h = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    if (h == NULL) {
      Rf_error("cannot load the ricemath-unitary C library from '%s'", path);
    }
  } else {
    const char *env = getenv("RICEMATH_UNITARY_LIB");
    if (env != NULL && env[0] != '\0') {
      h = dlopen(env, RTLD_NOW | RTLD_LOCAL);
    } else {
      h = dlopen("libricemath_unitary_capi.so", RTLD_NOW | RTLD_LOCAL);
      if (h == NULL) {
        h = dlopen("libricemath_unitary_capi.dylib", RTLD_NOW | RTLD_LOCAL);
      }
    }
    if (h == NULL) {
      Rf_error("cannot load the ricemath-unitary C library: set RICEMATH_UNITARY_LIB to its file");
    }
  }
  lib_handle = h;
}

static void *find_symbol(const char *name) {
  void *p;
  open_library(NULL);
  p = dlsym(lib_handle, name);
  if (p == NULL) {
    Rf_error("the ricemath-unitary C library has no symbol %s", name);
  }
  return p;
}

SEXP rmu_load(SEXP path) {
  if (TYPEOF(path) != STRSXP || XLENGTH(path) != 1) {
    Rf_error("path must be one string");
  }
  open_library(CHAR(STRING_ELT(path, 0)));
  return Rf_ScalarLogical(1);
}

SEXP rmu_version(void) {
  typedef const char *(*vf)(void);
  vf f;
  void *p = find_symbol("rm_unitary_version");
  memcpy(&f, &p, sizeof f);
  return Rf_mkString(f());
}

SEXP rmu_error_kind_name(SEXP code) {
  typedef const char *(*nf)(int32_t);
  nf f;
  const char *s;
  void *p = find_symbol("rm_unitary_error_kind_name");
  memcpy(&f, &p, sizeof f);
  s = f((int32_t)Rf_asInteger(code));
  return Rf_mkString(s == NULL ? "" : s);
}

#define CASE(SIG, PARAMS, CALL)                                                                  \
  case SIG: {                                                                                    \
    typedef int32_t (*F) PARAMS;                                                                 \
    F f;                                                                                         \
    memcpy(&f, &fp, sizeof f);                                                                   \
    return f CALL;                                                                               \
  }

#define DEFINE_CALL(T, SUF)                                                                      \
  static int32_t call_##SUF(const rmu_entry *e, void *fp, const double *sc, void **in,           \
                            size_t d, size_t ul, size_t vl, void *out, void *out2,               \
                            rm_unitary_error_detail *det) {                                      \
    switch (e->sig) {                                                                            \
      CASE(S1, (T, void *, void *), ((T)sc[0], out, det))                                        \
      CASE(S2, (T, T, void *, void *), ((T)sc[0], (T)sc[1], out, det))                           \
      CASE(S3, (T, T, T, void *, void *), ((T)sc[0], (T)sc[1], (T)sc[2], out, det))              \
      CASE(P1, (void *, void *, void *), (in[0], out, det))                                      \
      CASE(P2, (void *, void *, void *, void *), (in[0], in[1], out, det))                       \
      CASE(P1T, (void *, T, void *, void *), (in[0], (T)sc[0], out, det))                        \
      CASE(P2T, (void *, void *, T, void *, void *), (in[0], in[1], (T)sc[0], out, det))         \
      CASE(P1O2, (void *, void *, void *, void *), (in[0], out, out2, det))                      \
      CASE(D1, (size_t, void *, size_t, void *, void *), (d, in[0], ul, out, det))               \
      CASE(D2, (size_t, void *, size_t, void *, size_t, void *, void *),                         \
           (d, in[0], ul, in[1], vl, out, det))                                                  \
      default: {                                                                                 \
        typedef int32_t (*F)(void *, size_t, void *, void *);                                    \
        F f;                                                                                     \
        memcpy(&f, &fp, sizeof f);                                                               \
        return f(in[0], ul, out, det);                                                           \
      }                                                                                          \
    }                                                                                            \
  }

DEFINE_CALL(double, f64)
DEFINE_CALL(float, f32)

static const rmu_entry *find_entry(const char *name) {
  size_t i;
  for (i = 0; i < sizeof table / sizeof table[0]; i++) {
    if (strcmp(table[i].name, name) == 0) {
      return &table[i];
    }
  }
  return NULL;
}

/* Copy n numbers into a buffer of single or double precision numbers. */
static void *make_buffer(const double *x, size_t n, int is32) {
  size_t i;
  if (is32) {
    float *b = (float *)R_alloc(n + 1, sizeof(float));
    for (i = 0; i < n; i++) {
      b[i] = (float)x[i];
    }
    return b;
  }
  {
    double *b = (double *)R_alloc(n + 1, sizeof(double));
    for (i = 0; i < n; i++) {
      b[i] = x[i];
    }
    return b;
  }
}

static double read_real(const void *buf, size_t i, int is32) {
  if (is32) {
    float v;
    memcpy(&v, (const char *)buf + i * sizeof(float), sizeof v);
    return (double)v;
  }
  {
    double v;
    memcpy(&v, (const char *)buf + i * sizeof(double), sizeof v);
    return v;
  }
}

static SEXP named_list(int status, SEXP values, const char *field, const char *reason) {
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 4));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 4));
  SET_STRING_ELT(names, 0, Rf_mkChar("status"));
  SET_STRING_ELT(names, 1, Rf_mkChar("values"));
  SET_STRING_ELT(names, 2, Rf_mkChar("field"));
  SET_STRING_ELT(names, 3, Rf_mkChar("reason"));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(status));
  SET_VECTOR_ELT(res, 1, values);
  SET_VECTOR_ELT(res, 2, Rf_mkString(field));
  SET_VECTOR_ELT(res, 3, Rf_mkString(reason));
  Rf_setAttrib(res, R_NamesSymbol, names);
  UNPROTECT(2);
  return res;
}

static SEXP result_values(const rmu_entry *e, const void *outb, const void *outb2, int is32) {
  int n, i;
  SEXP vals;
  size_t esz = is32 ? sizeof(float) : sizeof(double);
  if (e->out == O_I32) {
    int32_t v;
    memcpy(&v, outb, sizeof v);
    return Rf_ScalarReal((double)v);
  }
  if (e->out == O_U32) {
    uint32_t v;
    memcpy(&v, outb, sizeof v);
    return Rf_ScalarReal((double)v);
  }
  if (e->out == O_CH) {
    /* theta[4], raw[3], c[3], then 10 moves of three int32, then the count. */
    vals = PROTECT(Rf_allocVector(REALSXP, 41));
    for (i = 0; i < 10; i++) {
      REAL(vals)[i] = read_real(outb, (size_t)i, is32);
    }
    for (i = 0; i < 30; i++) {
      int32_t v;
      memcpy(&v, (const char *)outb + 10 * esz + (size_t)i * 4, sizeof v);
      REAL(vals)[10 + i] = (double)v;
    }
    {
      uint32_t cnt;
      memcpy(&cnt, (const char *)outb + 10 * esz + 120, sizeof cnt);
      REAL(vals)[40] = (double)cnt;
    }
    UNPROTECT(1);
    return vals;
  }
  n = out_count[e->out];
  vals = PROTECT(Rf_allocVector(REALSXP, e->sig == P1O2 ? n + 1 : n));
  for (i = 0; i < n; i++) {
    REAL(vals)[i] = read_real(outb, (size_t)i, is32);
  }
  if (e->sig == P1O2) {
    REAL(vals)[n] = read_real(outb2, 0, is32);
  }
  UNPROTECT(1);
  return vals;
}

/* .Call(name, single_precision, args): args is a list of real vectors. */
SEXP rmu_call(SEXP name, SEXP single, SEXP args) {
  const rmu_entry *e;
  char symbol[96];
  void *fp;
  int is32 = Rf_asLogical(single) == 1;
  double sc[3] = {0.0, 0.0, 0.0};
  void *in[2] = {NULL, NULL};
  size_t lens[2] = {0, 0};
  size_t d = 0, ul = 0, vl = 0;
  int nscalar = 0, nvec = 0, has_d = 0;
  R_xlen_t pos = 0, k;
  double outb[64];
  double outb2[8];
  rm_unitary_error_detail det;
  int32_t status;
  char field[sizeof det.field + 1];
  char reason[sizeof det.reason + 1];
  SEXP vals, res;

  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(args) != VECSXP) {
    Rf_error("bad call");
  }
  e = find_entry(CHAR(STRING_ELT(name, 0)));
  if (e == NULL) {
    Rf_error("unknown function");
  }
  switch (e->sig) {
  case S1: nscalar = 1; break;
  case S2: nscalar = 2; break;
  case S3: nscalar = 3; break;
  case P1: case P1O2: case PL: nvec = 1; break;
  case P2: nvec = 2; break;
  case P1T: nvec = 1; nscalar = 1; break;
  case P2T: nvec = 2; nscalar = 1; break;
  case D1: nvec = 1; has_d = 1; break;
  default: nvec = 2; has_d = 1; break;
  }
  if (XLENGTH(args) != (R_xlen_t)(nscalar + nvec + has_d)) {
    Rf_error("wrong number of arguments");
  }
  for (k = 0; k < XLENGTH(args); k++) {
    if (TYPEOF(VECTOR_ELT(args, k)) != REALSXP) {
      Rf_error("every argument must be a real vector");
    }
  }
  if (has_d) {
    SEXP dv = VECTOR_ELT(args, pos++);
    double dd;
    if (XLENGTH(dv) != 1) {
      Rf_error("the dimension must be one number");
    }
    dd = REAL(dv)[0];
    if (!(dd >= 0.0 && dd <= 1048576.0) || dd != (double)(size_t)dd) {
      return named_list(RM_UNITARY_INVALID_INPUT, R_NilValue, "d", "the dimension is not a whole number");
    }
    d = (size_t)dd;
  }
  for (k = 0; k < nvec; k++) {
    SEXP v = VECTOR_ELT(args, pos++);
    size_t n = (size_t)XLENGTH(v);
    int want = k == 0 ? e->n1 : e->n2;
    if (want > 0 && n != (size_t)want) {
      Rf_error("argument %d must have %d numbers", (int)k + 1, want);
    }
    if (has_d && n % 2 != 0) {
      Rf_error("a complex matrix must have an even count of numbers");
    }
    in[k] = make_buffer(REAL(v), n, is32);
    lens[k] = n;
  }
  for (k = 0; k < nscalar; k++) {
    SEXP v = VECTOR_ELT(args, pos++);
    if (XLENGTH(v) != 1) {
      Rf_error("a scalar argument must be one number");
    }
    sc[k] = REAL(v)[0];
  }
  if (has_d) {
    ul = lens[0] / 2;
    vl = lens[1] / 2;
  } else if (e->sig == PL) {
    ul = lens[0];
  }

  snprintf(symbol, sizeof symbol, "rm_unitary_%s%s", e->name, is32 ? "_f32" : "");
  fp = find_symbol(symbol);
  memset(outb, 0, sizeof outb);
  memset(outb2, 0, sizeof outb2);
  memset(&det, 0, sizeof det);
  status = is32 ? call_f32(e, fp, sc, in, d, ul, vl, outb, outb2, &det)
                : call_f64(e, fp, sc, in, d, ul, vl, outb, outb2, &det);
  memcpy(field, det.field, sizeof det.field);
  field[sizeof det.field] = '\0';
  memcpy(reason, det.reason, sizeof det.reason);
  reason[sizeof det.reason] = '\0';
  if (status != RM_UNITARY_OK) {
    return named_list((int)status, R_NilValue, field, reason);
  }
  vals = PROTECT(result_values(e, outb, outb2, is32));
  res = named_list(0, vals, "", "");
  UNPROTECT(1);
  return res;
}

static const R_CallMethodDef call_methods[] = {
    {"rmu_call", (DL_FUNC)&rmu_call, 3},
    {"rmu_load", (DL_FUNC)&rmu_load, 1},
    {"rmu_version", (DL_FUNC)&rmu_version, 0},
    {"rmu_error_kind_name", (DL_FUNC)&rmu_error_kind_name, 1},
    {NULL, NULL, 0}};

void R_init_ricemathunitary(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
