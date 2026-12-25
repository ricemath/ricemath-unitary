program quickstart
  use ricemath_unitary
  implicit none
  complex(dp) :: x(2, 2)
  real(dp) :: nan, zero
  integer :: status
  character(len=128) :: message

  ! A gate: turn one qubit about the X axis by pi/2 radians.
  call rm_rx(1.5707963267948966_dp, x, status)
  print '(a,i0)', 'status: ', status
  print '(a,f9.6,a,f9.6)', 'x(1,1) real: ', real(x(1, 1), dp), '  x(1,2) imaginary: ', aimag(x(1, 2))

  ! An error: the angle is NaN, so the call gives a status that is not 0.
  zero = 0.0_dp
  nan = zero / zero
  call rm_rx(nan, x, status, message)
  print '(a,i0)', 'status: ', status
  print '(a,a)', 'message: ', trim(message)
end program quickstart
