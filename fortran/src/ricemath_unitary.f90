!> Fortran binding of the ricemath-unitary C library (double precision).
!>
!> A matrix is a Fortran array: a(i,j) is row i, column j. Every routine ends with an integer
!> `status` (0 is success) and an optional `message`. No routine stops the program.
module ricemath_unitary
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: dp = c_double
  integer, parameter, public :: RM_OK = 0
  integer, parameter, public :: RM_INVALID_INPUT = 1
  integer, parameter, public :: RM_NO_VALUE = 2
  integer, parameter, public :: RM_NULL_POINTER = 3
  integer, parameter, public :: RM_PANIC = 4
  integer, parameter, public :: RM_UNKNOWN_ERROR = 5

  !> The C error detail record.
  type, bind(C) :: c_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type c_detail

  !> The C chamber reduction record.
  type, bind(C) :: c_chamber
    real(c_double) :: theta(4), raw(3), c(3)
    integer(c_int32_t) :: moves(3, 10)
    integer(c_int32_t) :: count
  end type c_chamber

  !> Euler angles of a one-qubit gate.
  type, public :: euler_angles
    real(dp) :: theta = 0, phi = 0, lambda = 0, phase = 0
  end type euler_angles
  !> Result of rm_weyl_chamber.
  type, public :: chamber_reduction
    real(dp) :: theta(4) = 0, raw(3) = 0, c(3) = 0
    integer :: move_kind(10) = 0, move_a(10) = 0, move_b(10) = 0
    integer :: count = 0
  end type chamber_reduction
  !> Result of rm_kron_factor.
  type, public :: local_factors
    real(dp) :: phase = 0
    complex(dp) :: a(2, 2) = 0, b(2, 2) = 0
  end type local_factors
  !> Result of rm_kak_decompose.
  type, public :: kak_decomposition
    real(dp) :: phase = 0
    complex(dp) :: a0(2, 2) = 0, a1(2, 2) = 0, b0(2, 2) = 0, b1(2, 2) = 0
    real(dp) :: c(3) = 0
  end type kak_decomposition
  !> Result of rm_symmetric_unitary_eigen.
  type, public :: symmetric_eigen
    real(dp) :: phases(4) = 0
    real(dp) :: o(4, 4) = 0
  end type symmetric_eigen

  ! In the C structures every matrix is row-major pairs of doubles (re, im), so the interfaces
  ! take plain double arrays of the same length.
  interface
    function c_rx(t, o, d) bind(C, name="rm_unitary_rx") result(s)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: o(8)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_rx
    function c_ry(t, o, d) bind(C, name="rm_unitary_ry") result(s)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: o(8)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_ry
    function c_rz(t, o, d) bind(C, name="rm_unitary_rz") result(s)
      import
      real(c_double), value :: t
      real(c_double), intent(out) :: o(8)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_rz
    function c_u3(t, p, l, o, d) bind(C, name="rm_unitary_u3") result(s)
      import
      real(c_double), value :: t, p, l
      real(c_double), intent(out) :: o(8)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_u3
    function c_canonical_gate(a, b, c, o, d) bind(C, name="rm_unitary_canonical_gate") result(s)
      import
      real(c_double), value :: a, b, c
      real(c_double), intent(out) :: o(32)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_canonical_gate
    function c_kron(a, b, o, d) bind(C, name="rm_unitary_kron") result(s)
      import
      real(c_double), intent(in) :: a(8), b(8)
      real(c_double), intent(out) :: o(32)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_kron
    function c_special_unitary(u, ox, og, d) bind(C, name="rm_unitary_special_unitary") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: ox(32), og
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_special_unitary
    function c_magic_basis(u, o, d) bind(C, name="rm_unitary_magic_basis") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(32)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_magic_basis
    function c_from_magic_basis(u, o, d) bind(C, name="rm_unitary_from_magic_basis") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(32)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_from_magic_basis
    function c_eigen(u, o, d) bind(C, name="rm_unitary_symmetric_unitary_eigen") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(20)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_eigen
    function c_unitarity_defect(n, u, ul, o, d) bind(C, name="rm_unitary_unitarity_defect") result(s)
      import
      integer(c_size_t), value :: n, ul
      real(c_double), intent(in) :: u(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_unitarity_defect
    function c_trace_overlap(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_trace_overlap") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o(2)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_trace_overlap
    function c_process_fidelity(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_process_fidelity") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_process_fidelity
    function c_agf(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_average_gate_fidelity") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_agf
    function c_agi(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_average_gate_infidelity") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_agi
    function c_frobenius(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_frobenius_distance") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_frobenius
    function c_phase_inv(n, u, ul, v, vl, o, d) bind(C, name="rm_unitary_phase_invariant_distance") result(s)
      import
      integer(c_size_t), value :: n, ul, vl
      real(c_double), intent(in) :: u(*), v(*)
      real(c_double), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_phase_inv
    function c_zyz(u, o, d) bind(C, name="rm_unitary_zyz_angles") result(s)
      import
      real(c_double), intent(in) :: u(8)
      real(c_double), intent(out) :: o(4)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_zyz
    function c_u3_angles(u, o, d) bind(C, name="rm_unitary_u3_angles") result(s)
      import
      real(c_double), intent(in) :: u(8)
      real(c_double), intent(out) :: o(4)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_u3_angles
    function c_zxz(u, o, d) bind(C, name="rm_unitary_zxz_angles") result(s)
      import
      real(c_double), intent(in) :: u(8)
      real(c_double), intent(out) :: o(4)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_zxz
    function c_weyl_chamber(ph, o, d) bind(C, name="rm_unitary_weyl_chamber") result(s)
      import
      real(c_double), intent(in) :: ph(4)
      type(c_chamber), intent(out) :: o
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_weyl_chamber
    function c_weyl_coordinates(u, o, d) bind(C, name="rm_unitary_weyl_coordinates") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(3)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_weyl_coordinates
    function c_makhlin(u, o, d) bind(C, name="rm_unitary_makhlin_invariants") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(3)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_makhlin
    function c_makhlin_weyl(c, o, d) bind(C, name="rm_unitary_makhlin_from_weyl") result(s)
      import
      real(c_double), intent(in) :: c(3)
      real(c_double), intent(out) :: o(3)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_makhlin_weyl
    function c_kak_decompose(u, o, d) bind(C, name="rm_unitary_kak_decompose") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(36)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_kak_decompose
    function c_kron_factor(u, o, d) bind(C, name="rm_unitary_kron_factor") result(s)
      import
      real(c_double), intent(in) :: u(32)
      real(c_double), intent(out) :: o(17)
      type(c_detail), intent(out) :: d
      integer(c_int32_t) :: s
    end function c_kron_factor
    function c_version() bind(C, name="rm_unitary_version") result(p)
      import
      type(c_ptr) :: p
    end function c_version
    function c_strlen(p) bind(C, name="strlen") result(n)
      import
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function c_strlen
  end interface

  public :: rm_rx, rm_ry, rm_rz, rm_u3, rm_canonical_gate, rm_kron, rm_special_unitary
  public :: rm_magic_basis, rm_from_magic_basis, rm_symmetric_unitary_eigen
  public :: rm_unitarity_defect, rm_trace_overlap, rm_process_fidelity
  public :: rm_average_gate_fidelity, rm_average_gate_infidelity
  public :: rm_frobenius_distance, rm_phase_invariant_distance
  public :: rm_zyz_angles, rm_u3_angles, rm_zxz_angles
  public :: rm_weyl_chamber, rm_weyl_coordinates, rm_makhlin_invariants
  public :: rm_makhlin_from_weyl, rm_kak_decompose, rm_kron_factor, rm_version

contains

  !> Set status and message from a C result.
  subroutine finish(s, d, status, message)
    integer(c_int32_t), intent(in) :: s
    type(c_detail), intent(in) :: d
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    integer :: i
    status = int(s)
    if (present(message)) then
      message = ' '
      if (s /= 0) then
        do i = 1, min(len(message), 128)
          if (d%reason(i) == c_null_char) exit
          message(i:i) = d%reason(i)
        end do
      end if
    end if
  end subroutine finish

  !> Flatten the leading n-by-n part of a into the row-major C layout.
  pure function pack_c(n, a) result(f)
    integer, intent(in) :: n
    complex(dp), intent(in) :: a(:, :)
    real(dp) :: f(2 * max(n * n, 1))
    integer :: i, j, k
    f = 0
    do i = 1, min(n, size(a, 1))
      do j = 1, min(n, size(a, 2))
        k = 2 * ((i - 1) * n + j - 1)
        f(k + 1) = real(a(i, j), dp)
        f(k + 2) = aimag(a(i, j))
      end do
    end do
  end function pack_c

  !> Read an n-by-n matrix from the row-major C layout.
  pure function unpack_c(n, f) result(a)
    integer, intent(in) :: n
    real(dp), intent(in) :: f(:)
    complex(dp) :: a(n, n)
    integer :: i, j, k
    do i = 1, n
      do j = 1, n
        k = 2 * ((i - 1) * n + j - 1)
        a(i, j) = cmplx(f(k + 1), f(k + 2), dp)
      end do
    end do
  end function unpack_c

  subroutine rm_rx(theta, out, status, message)
    real(dp), intent(in) :: theta
    complex(dp), intent(out) :: out(2, 2)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(8)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_rx(theta, o, d), d, status, message)
    out = unpack_c(2, o)
  end subroutine rm_rx

  subroutine rm_ry(theta, out, status, message)
    real(dp), intent(in) :: theta
    complex(dp), intent(out) :: out(2, 2)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(8)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_ry(theta, o, d), d, status, message)
    out = unpack_c(2, o)
  end subroutine rm_ry

  subroutine rm_rz(theta, out, status, message)
    real(dp), intent(in) :: theta
    complex(dp), intent(out) :: out(2, 2)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(8)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_rz(theta, o, d), d, status, message)
    out = unpack_c(2, o)
  end subroutine rm_rz

  subroutine rm_u3(theta, phi, lambda, out, status, message)
    real(dp), intent(in) :: theta, phi, lambda
    complex(dp), intent(out) :: out(2, 2)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(8)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_u3(theta, phi, lambda, o, d), d, status, message)
    out = unpack_c(2, o)
  end subroutine rm_u3

  subroutine rm_canonical_gate(a, b, c, out, status, message)
    real(dp), intent(in) :: a, b, c
    complex(dp), intent(out) :: out(4, 4)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(32)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_canonical_gate(a, b, c, o, d), d, status, message)
    out = unpack_c(4, o)
  end subroutine rm_canonical_gate

  subroutine rm_kron(a, b, out, status, message)
    complex(dp), intent(in) :: a(2, 2), b(2, 2)
    complex(dp), intent(out) :: out(4, 4)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(32)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_kron(pack_c(2, a), pack_c(2, b), o, d), d, status, message)
    out = unpack_c(4, o)
  end subroutine rm_kron

  subroutine rm_special_unitary(u, x, g, status, message)
    complex(dp), intent(in) :: u(4, 4)
    complex(dp), intent(out) :: x(4, 4)
    real(dp), intent(out) :: g
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(32)
    type(c_detail) :: d
    o = 0; g = 0; d%code = 0
    call finish(c_special_unitary(pack_c(4, u), o, g, d), d, status, message)
    x = unpack_c(4, o)
  end subroutine rm_special_unitary

  subroutine rm_magic_basis(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    complex(dp), intent(out) :: out(4, 4)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(32)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_magic_basis(pack_c(4, u), o, d), d, status, message)
    out = unpack_c(4, o)
  end subroutine rm_magic_basis

  subroutine rm_from_magic_basis(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    complex(dp), intent(out) :: out(4, 4)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(32)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_from_magic_basis(pack_c(4, u), o, d), d, status, message)
    out = unpack_c(4, o)
  end subroutine rm_from_magic_basis

  subroutine rm_symmetric_unitary_eigen(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    type(symmetric_eigen), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(20)
    type(c_detail) :: d
    integer :: i, j
    o = 0; d%code = 0
    call finish(c_eigen(pack_c(4, u), o, d), d, status, message)
    out%phases = o(1:4)
    do i = 1, 4
      do j = 1, 4
        out%o(i, j) = o(4 + (i - 1) * 4 + j)
      end do
    end do
  end subroutine rm_symmetric_unitary_eigen

  subroutine rm_unitarity_defect(n, u, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_unitarity_defect(int(max(n, 0), c_size_t), pack_c(n, u), &
                                   int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_unitarity_defect

  subroutine rm_trace_overlap(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    complex(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(2)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_trace_overlap(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                                pack_c(n, v), int(max(n * n, 0), c_size_t), o, d), d, status, message)
    out = cmplx(o(1), o(2), dp)
  end subroutine rm_trace_overlap

  subroutine rm_process_fidelity(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_process_fidelity(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                                   pack_c(n, v), int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_process_fidelity

  subroutine rm_average_gate_fidelity(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_agf(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                      pack_c(n, v), int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_average_gate_fidelity

  subroutine rm_average_gate_infidelity(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_agi(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                      pack_c(n, v), int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_average_gate_infidelity

  subroutine rm_frobenius_distance(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_frobenius(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                            pack_c(n, v), int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_frobenius_distance

  subroutine rm_phase_invariant_distance(n, u, v, out, status, message)
    integer, intent(in) :: n
    complex(dp), intent(in) :: u(:, :), v(:, :)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_phase_inv(int(max(n, 0), c_size_t), pack_c(n, u), int(max(n * n, 0), c_size_t), &
                            pack_c(n, v), int(max(n * n, 0), c_size_t), out, d), d, status, message)
  end subroutine rm_phase_invariant_distance

  subroutine rm_zyz_angles(u, out, status, message)
    complex(dp), intent(in) :: u(2, 2)
    type(euler_angles), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(4)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_zyz(pack_c(2, u), o, d), d, status, message)
    out = euler_angles(o(1), o(2), o(3), o(4))
  end subroutine rm_zyz_angles

  subroutine rm_u3_angles(u, out, status, message)
    complex(dp), intent(in) :: u(2, 2)
    type(euler_angles), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(4)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_u3_angles(pack_c(2, u), o, d), d, status, message)
    out = euler_angles(o(1), o(2), o(3), o(4))
  end subroutine rm_u3_angles

  subroutine rm_zxz_angles(u, out, status, message)
    complex(dp), intent(in) :: u(2, 2)
    type(euler_angles), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(4)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_zxz(pack_c(2, u), o, d), d, status, message)
    out = euler_angles(o(1), o(2), o(3), o(4))
  end subroutine rm_zxz_angles

  subroutine rm_weyl_chamber(phases, out, status, message)
    real(dp), intent(in) :: phases(4)
    type(chamber_reduction), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_chamber) :: o
    type(c_detail) :: d
    o%theta = 0; o%raw = 0; o%c = 0; o%moves = 0; o%count = 0; d%code = 0
    call finish(c_weyl_chamber(phases, o, d), d, status, message)
    out%theta = o%theta; out%raw = o%raw; out%c = o%c; out%count = int(o%count)
    out%move_kind = int(o%moves(1, :))
    out%move_a = int(o%moves(2, :))
    out%move_b = int(o%moves(3, :))
  end subroutine rm_weyl_chamber

  subroutine rm_weyl_coordinates(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    real(dp), intent(out) :: out(3)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_weyl_coordinates(pack_c(4, u), out, d), d, status, message)
  end subroutine rm_weyl_coordinates

  subroutine rm_makhlin_invariants(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    real(dp), intent(out) :: out(3)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_makhlin(pack_c(4, u), out, d), d, status, message)
  end subroutine rm_makhlin_invariants

  subroutine rm_makhlin_from_weyl(c, out, status, message)
    real(dp), intent(in) :: c(3)
    real(dp), intent(out) :: out(3)
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    type(c_detail) :: d
    out = 0; d%code = 0
    call finish(c_makhlin_weyl(c, out, d), d, status, message)
  end subroutine rm_makhlin_from_weyl

  subroutine rm_kak_decompose(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    type(kak_decomposition), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(36)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_kak_decompose(pack_c(4, u), o, d), d, status, message)
    ! C order: phase, a0, a1, c(3), b0, b1.
    out%phase = o(1)
    out%a0 = unpack_c(2, o(2:9))
    out%a1 = unpack_c(2, o(10:17))
    out%c = o(18:20)
    out%b0 = unpack_c(2, o(21:28))
    out%b1 = unpack_c(2, o(29:36))
  end subroutine rm_kak_decompose

  subroutine rm_kron_factor(u, out, status, message)
    complex(dp), intent(in) :: u(4, 4)
    type(local_factors), intent(out) :: out
    integer, intent(out) :: status
    character(len=*), intent(out), optional :: message
    real(dp) :: o(17)
    type(c_detail) :: d
    o = 0; d%code = 0
    call finish(c_kron_factor(pack_c(4, u), o, d), d, status, message)
    out%phase = o(1)
    out%a = unpack_c(2, o(2:9))
    out%b = unpack_c(2, o(10:17))
  end subroutine rm_kron_factor

  !> The version text of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    type(c_ptr) :: p
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    p = c_version()
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function rm_version

end module ricemath_unitary
