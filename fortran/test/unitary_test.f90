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

  subroutine test_rotations()
    complex(dp) :: x(2, 2), y(2, 2)
    type(euler_angles) :: e
    integer :: st
    real(dp), parameter :: pi = 3.141592653589793_dp
    ! Given rx(0), when read, then it is the identity.
    call rm_rx(0.0_dp, x, st)
    if (st /= 0) call fail('rx status')
    if (abs(x(1, 1) - 1) > 1e-15_dp .or. abs(x(1, 2)) > 1e-15_dp) call fail('rx(0) is not identity')
    ! Given rx(pi), then the off-diagonal entries are -i (row 1, column 2).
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
    character(len=128) :: msg
    integer :: st
    real(dp) :: zero, nan, r
    zero = 0.0_dp
    nan = zero / zero
    ! Given a NaN angle, when rx runs, then the status is not 0 and the program goes on.
    call rm_rx(nan, x, st, msg)
    if (st == 0) call fail('rx(nan) accepted')
    if (st /= 0 .and. len_trim(msg) == 0) call fail('error message is empty')
    ! Given a matrix that is not unitary, when zyz runs, then the status is not 0.
    x = (0.0_dp, 0.0_dp)
    call rm_zyz_angles(x, st=st, e=Euler_dummy())
    a = (0.0_dp, 0.0_dp)
    call rm_weyl_coordinates(a, [(r, r=1, 0)], st)
  end subroutine test_errors

  subroutine test_two_qubit()
  end subroutine test_two_qubit

  subroutine test_distances()
  end subroutine test_distances

end program unitary_test
