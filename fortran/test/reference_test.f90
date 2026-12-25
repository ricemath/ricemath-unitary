!> Checks the 29 functions that were added to the Fortran binding against the double-precision
!> reference files of tests/data/ (read in place, never copied). Each row is checked with the
!> bound |y - o| <= k * eps * scale of the row; a row with an error column must give a status
!> that is not 0. The test is run from the folder fortran/ (fpm does this).
program reference_test
  use ricemath_unitary
  implicit none
  integer, parameter :: maxline = 65536, nf = 12
  character(len=*), parameter :: dir = '../tests/data/'
  character(len=maxline) :: line
  character(len=16384) :: f(nf)
  character(len=40) :: seen(64)
  integer :: seen_n(64), nseen, failures, i

  failures = 0; nseen = 0; seen_n = 0
  ! Given a reference file, when each row is run, then the result is inside the bound of the row.
  ! layout: file, column of args, error, o, scale, k, tol, ints (0 when the file has none)
  call check_file('euler_other.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('euler_sx.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('gates2.tsv', 5, 6, 7, 8, 9, 0)
  call check_file('synthesis.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('diamond.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('operator_schmidt.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('ent_power.tsv', 3, 4, 5, 6, 7, 0)
  call check_file('canonical_fidelity.tsv', 3, 4, 5, 7, 8, 0)
  call check_file('weyl_class.tsv', 3, 5, 6, 7, 8, 4)
  call check_file('weyl_mirror.tsv', 3, 5, 6, 7, 8, 4)
  do i = 1, nseen
    print '(a,a,a,i0)', 'reference_test: ', trim(seen(i)), ' rows ', seen_n(i)
  end do
  ! Given the list of new functions, when the rows are counted, then each has at least one row.
  call need('xyx_angles'); call need('xzx_angles'); call need('yzy_angles')
  call need('zsx_angles'); call need('psx_angles'); call need('rxx'); call need('ryy'); call need('rzz')
  call need('fsim'); call need('controlled'); call need('entangling_power')
  call need('entangling_power_from_weyl'); call need('locally_equivalent')
  call need('operator_schmidt_from_weyl'); call need('operator_entanglement_from_weyl')
  call need('operator_entanglement'); call need('diamond_distance_one_qubit')
  call need('diamond_distance_from_phases'); call need('canonical_overlap')
  call need('canonical_process_fidelity'); call need('canonical_average_gate_infidelity')
  call need('three_cnot_angles'); call need('three_cnot_circuit'); call need('synthesize')
  call need('mirror_weyl_coordinates'); call need('mirror_from_weyl'); call need('cnot_count')
  call need('cnot_count_from_weyl'); call need('is_perfect_entangler')
  if (failures /= 0) then
    print '(a,i0,a)', 'reference_test: ', failures, ' failures'
    error stop 1
  end if
  print '(a)', 'reference_test: ok'

contains

  subroutine need(name)
    character(len=*), intent(in) :: name
    integer :: j
    do j = 1, nseen
      if (trim(seen(j)) == name) then
        if (seen_n(j) > 0) return
      end if
    end do
    failures = failures + 1
    print '(a,a)', 'reference_test: FAIL no rows for ', name
  end subroutine need

  subroutine count_row(name)
    character(len=*), intent(in) :: name
    integer :: j
    do j = 1, nseen
      if (trim(seen(j)) == name) then
        seen_n(j) = seen_n(j) + 1
        return
      end if
    end do
    nseen = nseen + 1
    seen(nseen) = name
    seen_n(nseen) = 1
  end subroutine count_row

  subroutine split_tabs(s, n)
    character(len=*), intent(in) :: s
    integer, intent(out) :: n
    integer :: p, q, e
    f = ' '
    n = 0
    p = 1
    e = len_trim(s)
    do while (p <= e + 1 .and. n < nf)
      q = index(s(p:e), achar(9))
      n = n + 1
      if (q == 0) then
        f(n) = s(p:e)
        exit
      end if
      f(n) = s(p:p + q - 2)
      p = p + q
    end do
  end subroutine split_tabs

  !> Read the numbers of a semicolon list; n is 0 for the field "-".
  subroutine numbers(field, v, n)
    character(len=*), intent(in) :: field
    real(dp), intent(out) :: v(:)
    integer, intent(out) :: n
    character(len=len(field)) :: t
    integer :: j, ios
    n = 0
    t = adjustl(field)
    if (len_trim(t) == 0 .or. trim(t) == '-') return
    do j = 1, len_trim(t)
      if (t(j:j) == ';') t(j:j) = ','
    end do
    n = 1
    do j = 1, len_trim(t)
      if (t(j:j) == ',') n = n + 1
    end do
    read (t, *, iostat=ios) v(1:n)
    if (ios /= 0) then
      n = -1
    end if
  end subroutine numbers

  subroutine check_file(file, ca, ce, co, cs, ck, ctol)
    character(len=*), intent(in) :: file
    integer, intent(in) :: ca, ce, co, cs, ck, ctol
    real(dp) :: x(1024), want(1024), sc(8), kk(8), got(1024), tol, bound, eps
    integer :: unit, ios, nfld, nx, nw, ns, nk, ng, st, i, idx, first, last
    logical :: header
    character(len=64) :: fname
    eps = epsilon(1.0_dp)
    open (newunit=unit, file=dir // file, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      failures = failures + 1
      print '(a,a)', 'reference_test: FAIL cannot open ', file
      return
    end if
    header = .true.
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split_tabs(line, nfld)
      fname = trim(f(1))
      call numbers(f(ca), x, nx)
      if (nx < 0) then
        failures = failures + 1
        print '(a,a,a)', 'reference_test: FAIL unreadable args in ', file, fname
        cycle
      end if
      tol = 0
      if (ctol > 0) then
        call numbers(f(ctol), sc, ns)
        if (ns == 1) tol = sc(1)
      end if
      call call_binding(trim(fname), x, nx, tol, ctol, got, ng, st)
      if (st == -99) cycle
      call count_row(fname)
      if (trim(f(ce)) /= '-') then
        ! Given an invalid input, then the status is not 0.
        if (st == 0) then
          failures = failures + 1
          print '(a,a,a,a)', 'reference_test: FAIL ', trim(fname), ' accepted an invalid input, case ', trim(f(2))
        end if
        cycle
      end if
      if (st /= 0) then
        failures = failures + 1
        print '(a,a,a,a,i0)', 'reference_test: FAIL ', trim(fname), ' status ', trim(f(2)), st
        cycle
      end if
      call numbers(f(co), want, nw)
      call numbers(f(cs), sc, ns)
      call numbers(f(ck), kk, nk)
      first = 1; last = nw
      if (file == 'canonical_fidelity.tsv') then
        select case (trim(fname))
        case ('canonical_overlap'); first = 1; last = 2
        case ('canonical_process_fidelity'); first = 3; last = 3
        case default; first = 4; last = 4
        end select
      end if
      if (last - first + 1 /= ng) then
        failures = failures + 1
        print '(a,a,a)', 'reference_test: FAIL length of ', trim(fname), ' result'
        cycle
      end if
      do i = first, last
        idx = i - first + 1
        bound = kk(min(i, nk)) * eps * sc(min(i, ns))
        if (.not. (abs(got(idx) - want(i)) <= bound)) then
          failures = failures + 1
          print '(a,a,a,a,i0,2es24.16)', 'reference_test: FAIL ', trim(fname), ' ', trim(f(2)), idx, got(idx), want(i)
          exit
        end if
      end do
    end do
    close (unit)
  end subroutine check_file

  !> Run one function. st is -99 when the function is not one of the new ones.
  subroutine call_binding(fname, v, n, tol, ctol, out, m, st)
    character(len=*), intent(in) :: fname
    real(dp), intent(in) :: v(:), tol
    integer, intent(in) :: n, ctol
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: m, st
    complex(dp) :: a(2, 2), b(2, 2), p(4, 4), q(4, 4), z
    type(euler_angles) :: e
    type(sx_angles) :: s
    real(dp) :: r, t3(3), t4(4)
    integer :: cnt
    logical :: flag
    m = 0; st = -99; out = 0
    select case (fname)
    case ('xyx_angles', 'xzx_angles', 'yzy_angles')
      call mat(2, v, n, a)
      if (fname == 'xyx_angles') call rm_xyx_angles(a, e, st)
      if (fname == 'xzx_angles') call rm_xzx_angles(a, e, st)
      if (fname == 'yzy_angles') call rm_yzy_angles(a, e, st)
      out(1:4) = [e%theta, e%phi, e%lambda, e%phase]; m = 4
    case ('zsx_angles', 'psx_angles')
      call mat(2, v, n, a)
      if (fname == 'zsx_angles') call rm_zsx_angles(a, s, st)
      if (fname == 'psx_angles') call rm_psx_angles(a, s, st)
      out(1:4) = [s%a2, s%a1, s%a0, s%phase]; m = 4
    case ('rxx'); call rm_rxx(v(1), q, st); call put(q, out, m)
    case ('ryy'); call rm_ryy(v(1), q, st); call put(q, out, m)
    case ('rzz'); call rm_rzz(v(1), q, st); call put(q, out, m)
    case ('fsim'); call rm_fsim(v(1), v(2), q, st); call put(q, out, m)
    case ('controlled')
      call mat(2, v, n, a)
      call rm_controlled(a, q, st); call put(q, out, m)
    case ('entangling_power_from_weyl'); call rm_entangling_power_from_weyl(v(1:3), r, st); out(1) = r; m = 1
    case ('operator_entanglement_from_weyl'); call rm_operator_entanglement_from_weyl(v(1:3), r, st); out(1) = r; m = 1
    case ('operator_schmidt_from_weyl'); call rm_operator_schmidt_from_weyl(v(1:3), t4, st); out(1:4) = t4; m = 4
    case ('entangling_power'); call mat(4, v, n, p); call rm_entangling_power(p, r, st); out(1) = r; m = 1
    case ('operator_entanglement'); call mat(4, v, n, p); call rm_operator_entanglement(p, r, st); out(1) = r; m = 1
    case ('locally_equivalent')
      call mat(4, v(1:min(n, 32)), min(n, 32), p)
      if (n >= 65) then
        call mat(4, v(33:64), 32, q)
        call rm_locally_equivalent(p, q, v(65), flag, st); out(1) = merge(1.0_dp, 0.0_dp, flag); m = 1
      else
        st = -99
      end if
    case ('diamond_distance_one_qubit')
      if (n /= 16) then
        st = -99
      else
        call mat(2, v(1:8), 8, a); call mat(2, v(9:16), 8, b)
        call rm_diamond_distance_one_qubit(a, b, r, st); out(1) = r; m = 1
      end if
    case ('diamond_distance_from_phases'); call rm_diamond_distance_from_phases(v(1:n), r, st); out(1) = r; m = 1
    case ('canonical_overlap')
      call rm_canonical_overlap(v(1:3), v(4:6), z, st); out(1) = real(z, dp); out(2) = aimag(z); m = 2
    case ('canonical_process_fidelity'); call rm_canonical_process_fidelity(v(1:3), v(4:6), r, st); out(1) = r; m = 1
    case ('canonical_average_gate_infidelity')
      call rm_canonical_average_gate_infidelity(v(1:3), v(4:6), r, st); out(1) = r; m = 1
    case ('three_cnot_angles'); call rm_three_cnot_angles(v(1:3), t3, st); out(1:3) = t3; m = 3
    case ('three_cnot_circuit'); call rm_three_cnot_circuit(v(1:3), q, st); call put(q, out, m)
    case ('synthesize'); call mat(4, v, n, p); call rm_synthesize(p, q, st); call put(q, out, m)
    case ('mirror_weyl_coordinates'); call mat(4, v, n, p); call rm_mirror_weyl_coordinates(p, t3, st); out(1:3) = t3; m = 3
    case ('mirror_from_weyl'); call rm_mirror_from_weyl(v(1:3), t3, st); out(1:3) = t3; m = 3
    case ('cnot_count_from_weyl'); call rm_cnot_count_from_weyl(v(1:3), tol, cnt, st); out(1) = cnt; m = 1
    case ('cnot_count'); call mat(4, v, n, p); call rm_cnot_count(p, tol, cnt, st); out(1) = cnt; m = 1
    case ('is_perfect_entangler')
      call rm_is_perfect_entangler(v(1:3), flag, st); out(1) = merge(1.0_dp, 0.0_dp, flag); m = 1
    case default
      st = -99
    end select
  end subroutine call_binding

  !> A matrix from row-major (re, im) pairs; a short list leaves the matrix zero (the binding then
  !> must still answer with a status).
  subroutine mat(d, v, n, a)
    integer, intent(in) :: d, n
    real(dp), intent(in) :: v(:)
    complex(dp), intent(out) :: a(:, :)
    integer :: i, j, k
    a = (0.0_dp, 0.0_dp)
    if (n < 2 * d * d) return
    do i = 1, d
      do j = 1, d
        k = 2 * ((i - 1) * d + j - 1)
        a(i, j) = cmplx(v(k + 1), v(k + 2), dp)
      end do
    end do
  end subroutine mat

  subroutine put(a, out, m)
    complex(dp), intent(in) :: a(:, :)
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: m
    integer :: i, j
    m = 0
    do i = 1, size(a, 1)
      do j = 1, size(a, 2)
        out(m + 1) = real(a(i, j), dp); out(m + 2) = aimag(a(i, j)); m = m + 2
      end do
    end do
  end subroutine put

end program reference_test
