program added
  use ricemath_unitary
  implicit none
  complex(dp) :: g(4, 4)
  real(dp) :: c(3), r, m(3)
  integer :: status, n
  logical :: flag
  type(sx_angles) :: s
  complex(dp) :: x(2, 2)
  real(dp) :: bad(3)

  c = [0.7853981633974483_dp, 0.0_dp, 0.0_dp]
  call rm_cnot_count_from_weyl(c, 1.0e-9_dp, n, status)
  print '(a,i0,a,i0)', 'cnot_count_from_weyl: ', n, ' status ', status
  call rm_is_perfect_entangler(c, flag, status)
  print '(a,l1)', 'is_perfect_entangler: ', flag
  call rm_entangling_power_from_weyl(c, r, status)
  print '(a,f9.6)', 'entangling_power_from_weyl: ', r
  call rm_mirror_from_weyl(c, m, status)
  print '(a,3f9.6)', 'mirror_from_weyl: ', m
  call rm_rzz(1.5707963267948966_dp, g, status)
  print '(a,f9.6,a,f9.6)', 'rzz(pi/2) entry (1,1): ', real(g(1, 1), dp), ' ', aimag(g(1, 1))
  call rm_rx(1.5707963267948966_dp, x, status)
  call rm_zsx_angles(x, s, status)
  print '(a,4f10.6)', 'zsx_angles of rx(pi/2): ', s%a2, s%a1, s%a0, s%phase
  call rm_canonical_process_fidelity(c, [0.0_dp, 0.0_dp, 0.0_dp], r, status)
  print '(a,f9.6)', 'canonical_process_fidelity: ', r
  bad = 0.0_dp
  bad(1) = bad(1) / bad(2)
  call rm_cnot_count_from_weyl(bad, 0.0_dp, n, status)
  print '(a,i0)', 'cnot_count_from_weyl with NaN: status ', status
end program added
