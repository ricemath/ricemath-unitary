!> Checks of the Fortran binding: results against identities of the math, and error statuses.
program unitary_test
  use ricemath_unitary
  implicit none
  integer :: failures
  failures = 0
  call test_rotations()
  call test_errors()
  call test_two_qubit()
  call test_distances()
  call test_cphase()
  if (len(rm_version()) == 0) call fail('version text is empty')
  if (failures /= 0) then
    print '(a,i0,a)', 'unitary_test: ', failures, ' failures'
    error stop 1
  end if
  print '(a)', 'unitary_test: ok'

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(a,a)', 'unitary_test: FAIL ', text
  end subroutine fail

  logical function near(a, b, tol)
    real(dp), intent(in) :: a, b, tol
    near = abs(a - b) <= tol
  end function near

  subroutine test_cphase()
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    complex(dp) :: q(4, 4)
    integer :: st
    real(dp), parameter :: pi = 3.141592653589793_dp
    ! Given phi = pi, when cphase runs, then the diagonal is 1, 1, 1, -1 and the rest is zero.
    call rm_cphase(pi, q, st)
    if (st /= 0) call fail('cphase status')
    if (abs(q(1, 1) - 1) > 1e-15_dp .or. abs(q(3, 3) - 1) > 1e-15_dp) call fail('cphase diagonal')
    if (abs(q(4, 4) + 1) > 1e-15_dp .or. abs(q(2, 3)) > 1e-15_dp) call fail('cphase last entry')
    ! Given phi = NaN, when cphase runs, then the status is not zero.
    call rm_cphase(ieee_value(1.0_dp, ieee_quiet_nan), q, st)
    if (st == 0) call fail('cphase accepted a non-finite angle')
  end subroutine test_cphase

  subroutine test_rotations()
    complex(dp) :: x(2, 2), y(2, 2)
    type(euler_angles) :: e
    integer :: st
    real(dp), parameter :: pi = 3.141592653589793_dp
    ! Given rx(0), when read, then it is the identity.
    call rm_rx(0.0_dp, x, st)
    if (st /= 0) call fail('rx status')
    if (abs(x(1, 1) - 1) > 1e-15_dp .or. abs(x(1, 2)) > 1e-15_dp) call fail('rx(0) is not identity')
    ! Given rx(pi), then the entry at row 1, column 2 is -i.
    call rm_rx(pi, x, st)
    if (abs(x(1, 2) - cmplx(0.0_dp, -1.0_dp, dp)) > 1e-12_dp) call fail('rx(pi) entry')
    ! Given the ZYZ angles of ry(0.7), when read, then theta is 0.7.
    call rm_ry(0.7_dp, y, st)
    call rm_zyz_angles(y, e, st)
    if (st /= 0 .or. .not. near(e%theta, 0.7_dp, 1e-12_dp)) call fail('zyz theta of ry')
    call rm_u3(0.3_dp, 0.4_dp, 0.5_dp, x, st)
    call rm_u3_angles(x, e, st)
    if (st /= 0 .or. .not. near(e%theta, 0.3_dp, 1e-12_dp)) call fail('u3 angles theta')
    call rm_zxz_angles(x, e, st)
    if (st /= 0) call fail('zxz status')
  end subroutine test_rotations

  subroutine test_errors()
    complex(dp) :: x(2, 2), a(4, 4)
    type(euler_angles) :: e
    character(len=128) :: msg
    integer :: st
    real(dp) :: zero, nan, c(3)
    zero = 0.0_dp
    nan = zero / zero
    ! Given a NaN angle, when rx runs, then the status is not 0 and the program goes on.
    call rm_rx(nan, x, st, msg)
    if (st == 0) call fail('rx(nan) accepted')
    if (st /= 0 .and. len_trim(msg) == 0) call fail('error message is empty')
    ! Given a matrix that is all zero, when zyz runs, then the status is not 0.
    x = (0.0_dp, 0.0_dp)
    call rm_zyz_angles(x, e, st, msg)
    if (st == 0) call fail('zero matrix accepted by zyz')
    a = (0.0_dp, 0.0_dp)
    call rm_weyl_coordinates(a, c, st)
    if (st == 0) call fail('zero matrix accepted by weyl_coordinates')
  end subroutine test_errors

  subroutine test_two_qubit()
    complex(dp) :: g(4, 4), a(2, 2), b(2, 2), k(4, 4)
    real(dp) :: c(3), m(3), d
    integer :: st
    type(kak_decomposition) :: kd
    type(local_factors) :: lf
    ! Given the canonical gate of (0.3, 0.2, 0.1), when its Weyl coordinates are read,
    ! then they are the same numbers.
    call rm_canonical_gate(0.3_dp, 0.2_dp, 0.1_dp, g, st)
    if (st /= 0) call fail('canonical gate status')
    call rm_weyl_coordinates(g, c, st)
    if (st /= 0) call fail('weyl status')
    if (.not. near(c(1), 0.3_dp, 1e-9_dp) .or. .not. near(c(3), 0.1_dp, 1e-9_dp)) call fail('weyl value')
    call rm_unitarity_defect(4, g, d, st)
    if (st /= 0 .or. d > 1e-12_dp) call fail('canonical gate is not unitary')
    ! Given a product gate, when its invariants are read, then the first one is 1.
    call rm_rx(0.4_dp, a, st)
    call rm_rz(1.1_dp, b, st)
    call rm_kron(a, b, k, st)
    call rm_makhlin_invariants(k, m, st)
    if (st /= 0 .or. .not. near(m(1), 1.0_dp, 1e-9_dp)) call fail('makhlin of a product gate')
    call rm_kron_factor(k, lf, st)
    if (st /= 0) call fail('kron_factor status')
    call rm_kak_decompose(g, kd, st)
    if (st /= 0) call fail('kak status')
  end subroutine test_two_qubit

  subroutine test_distances()
    complex(dp) :: a(2, 2), b(2, 2)
    real(dp) :: d
    integer :: st
    call rm_rx(0.5_dp, a, st)
    ! Given a gate and itself, when the distance is read, then it is 0 and the fidelity is 1.
    call rm_frobenius_distance(2, a, a, d, st)
    if (st /= 0 .or. d > 1e-15_dp) call fail('frobenius of equal gates')
    call rm_process_fidelity(2, a, a, d, st)
    if (st /= 0 .or. .not. near(d, 1.0_dp, 1e-12_dp)) call fail('fidelity of equal gates')
    call rm_rx(0.9_dp, b, st)
    call rm_phase_invariant_distance(2, a, b, d, st)
    if (st /= 0 .or. d <= 0.0_dp) call fail('distance of different gates')
  end subroutine test_distances

end program unitary_test
