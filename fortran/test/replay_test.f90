!> Replays the double-precision rows of the C library result stream through the Fortran binding.
!> The stream is named by the environment variable RICEMATH_UNITARY_RESULTS (the gate makes it).
!> Each row must give the same status and the same result bits.
program replay_test
  use, intrinsic :: iso_c_binding, only: c_int64_t, c_double
  use ricemath_unitary
  implicit none
  integer, parameter :: maxline = 32768
  character(len=maxline) :: line, path
  character(len=4096) :: f(8)
  character(len=:), allocatable :: name
  real(dp) :: x(2048), want(2048), got(2048)
  integer :: nx, nw, ng, ios, unit, rows, bad, skipped, code, status, nlim, i, nfield

  call get_environment_variable('RICEMATH_UNITARY_RESULTS', path, status=ios)
  if (ios /= 0 .or. len_trim(path) == 0) then
    print '(a)', 'replay_test: RICEMATH_UNITARY_RESULTS is not set'
    error stop 1
  end if
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'replay_test: cannot open the result stream'
    error stop 1
  end if
  rows = 0; bad = 0; skipped = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) /= 'R') cycle
    call split_tabs(line, f, nfield)
    if (nfield /= 8) then
      bad = bad + 1
      print '(a)', 'replay_test: bad row'
      cycle
    end if
    if (trim(f(2)) /= 'f64') cycle
    name = trim(f(3))
    call hex_list(f(5), x, nx)
    read (f(6), *) code
    call hex_list(f(7), want, nw)
    call run(name, x, nx, got, ng, status, nlim)
    if (status == -1) then
      skipped = skipped + 1
      cycle
    end if
    rows = rows + 1
    if (status /= code) then
      bad = bad + 1
      print '(a,a,a,i0,a,i0)', 'replay_test: ', name, ' status ', status, ' want ', code
    else if (code == 0) then
      if (nlim > 0) nw = nlim
      if (ng < nw) then
        bad = bad + 1
        print '(a,a,a)', 'replay_test: ', name, ' result is too short'
      else
        do i = 1, nw
          if (transfer(got(i), 1_c_int64_t) /= transfer(want(i), 1_c_int64_t)) then
            bad = bad + 1
            print '(a,a,a,i0)', 'replay_test: ', name, ' bits differ at ', i
            exit
          end if
        end do
      end if
    end if
  end do
  close (unit)
  print '(a,i0,a,i0,a,i0)', 'replay_test: rows ', rows, ' skipped ', skipped, ' bad ', bad
  if (rows == 0 .or. bad /= 0) error stop 1

contains

  subroutine split_tabs(s, parts, n)
    character(len=*), intent(in) :: s
    character(len=4096), intent(out) :: parts(8)
    integer, intent(out) :: n
    integer :: p, q, e
    parts = ' '
    n = 0
    p = 1
    e = len_trim(s)
    do while (p <= e + 1 .and. n < 8)
      q = index(s(p:e), achar(9))
      n = n + 1
      if (q == 0) then
        parts(n) = s(p:e)
        exit
      end if
      parts(n) = s(p:p + q - 2)
      p = p + q
    end do
  end subroutine split_tabs

  !> Read a list of comma-separated hex doubles from a field; the field was cut at 64 characters,
  !> so a long list is read from the full line (see hex_from_line).
  subroutine hex_list(field, v, n)
    character(len=*), intent(in) :: field
    real(dp), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: p, q, e
    character(len=16) :: tok
    n = 0
    e = len_trim(field)
    if (e == 0 .or. field(1:e) == '-') return
    p = 1
    do while (p <= e)
      q = index(field(p:e), ',')
      if (q == 0) q = e - p + 2
      tok = repeat('0', 16)
      tok(17 - (q - 1):16) = field(p:p + q - 2)
      n = n + 1
      v(n) = hex_double(tok)
      p = p + q
    end do
  end subroutine hex_list

  function hex_double(tok) result(r)
    character(len=16), intent(in) :: tok
    real(dp) :: r
    integer(c_int64_t) :: k
    read (tok, '(Z16)') k
    r = transfer(k, r)
  end function hex_double

  !> Call the binding. status is -1 when the row cannot be passed through the typed interface.
  subroutine run(fname, v, n, out, m, st, lim)
    character(len=*), intent(in) :: fname
    real(dp), intent(in) :: v(:)
    integer, intent(in) :: n
    real(dp), intent(out) :: out(:)
    integer, intent(out) :: m, st, lim
    complex(dp) :: a(2, 2), b(2, 2), p(4, 4), q(4, 4), r4(4, 4), r2(2, 2), z
    type(euler_angles) :: e
    type(chamber_reduction) :: ch
    type(kak_decomposition) :: k
    type(local_factors) :: lf
    type(symmetric_eigen) :: se
    real(dp) :: g, t3(3), s
    integer :: d, len_u
    complex(dp), allocatable :: u(:, :), w(:, :)
    m = 0; st = -1; lim = 0; out = 0
    select case (fname)
    case ('rx'); call rm_rx(v(1), r2, st); call put2(r2, out, m)
    case ('ry'); call rm_ry(v(1), r2, st); call put2(r2, out, m)
    case ('rz'); call rm_rz(v(1), r2, st); call put2(r2, out, m)
    case ('u3'); call rm_u3(v(1), v(2), v(3), r2, st); call put2(r2, out, m)
    case ('canonical_gate'); call rm_canonical_gate(v(1), v(2), v(3), r4, st); call put4(r4, out, m)
    case ('kron')
      call get_mat(2, v(1:8), a); call get_mat(2, v(9:16), b)
      call rm_kron(a, b, r4, st); call put4(r4, out, m)
    case ('magic_basis'); call get_mat(4, v, p); call rm_magic_basis(p, r4, st); call put4(r4, out, m)
    case ('from_magic_basis'); call get_mat(4, v, p); call rm_from_magic_basis(p, r4, st); call put4(r4, out, m)
    case ('special_unitary')
      call get_mat(4, v, p); call rm_special_unitary(p, q, g, st); call put4(q, out, m)
      m = m + 1; out(m) = g
    case ('symmetric_unitary_eigen')
      call get_mat(4, v, p); call rm_symmetric_unitary_eigen(p, se, st)
      out(1:4) = se%phases; m = 4
      call put_rows(se%o, out, m)
    case ('zyz_angles', 'u3_angles', 'zxz_angles')
      call get_mat(2, v, a)
      if (fname == 'zyz_angles') call rm_zyz_angles(a, e, st)
      if (fname == 'u3_angles') call rm_u3_angles(a, e, st)
      if (fname == 'zxz_angles') call rm_zxz_angles(a, e, st)
      out(1:4) = [e%theta, e%phi, e%lambda, e%phase]; m = 4
    case ('weyl_chamber')
      call rm_weyl_chamber(v(1:4), ch, st)
      out(1:4) = ch%theta; out(5:7) = ch%raw; out(8:10) = ch%c; m = 10; lim = 10
    case ('weyl_coordinates'); call get_mat(4, v, p); call rm_weyl_coordinates(p, t3, st); out(1:3) = t3; m = 3
    case ('makhlin_invariants'); call get_mat(4, v, p); call rm_makhlin_invariants(p, t3, st); out(1:3) = t3; m = 3
    case ('makhlin_from_weyl'); call rm_makhlin_from_weyl(v(1:3), t3, st); out(1:3) = t3; m = 3
    case ('kak_decompose')
      call get_mat(4, v, p); call rm_kak_decompose(p, k, st)
      out(1) = k%phase; m = 1
      call put2(k%a0, out, m); call put2(k%a1, out, m)
      out(m + 1:m + 3) = k%c; m = m + 3
      call put2(k%b0, out, m); call put2(k%b1, out, m)
    case ('kron_factor')
      call get_mat(4, v, p); call rm_kron_factor(p, lf, st)
      out(1) = lf%phase; m = 1
      call put2(lf%a, out, m); call put2(lf%b, out, m)
    case ('unitarity_defect', 'trace_overlap', 'process_fidelity', 'average_gate_fidelity', &
          'average_gate_infidelity', 'frobenius_distance', 'phase_invariant_distance')
      d = nint(v(1)); len_u = nint(v(2))
      if (d < 1 .or. d > 16 .or. len_u /= d * d) return
      if (fname == 'unitarity_defect') then
        if (n /= 2 + 2 * len_u) return
      else if (n /= 2 + 4 * len_u) then
        return
      end if
      allocate (u(d, d), w(d, d))
      call get_mat(d, v(3:2 + 2 * len_u), u)
      if (fname /= 'unitarity_defect') call get_mat(d, v(3 + 2 * len_u:2 + 4 * len_u), w)
      select case (fname)
      case ('unitarity_defect'); call rm_unitarity_defect(d, u, s, st)
      case ('trace_overlap')
        call rm_trace_overlap(d, u, w, z, st); out(1) = real(z, dp); out(2) = aimag(z); m = 2
      case ('process_fidelity'); call rm_process_fidelity(d, u, w, s, st)
      case ('average_gate_fidelity'); call rm_average_gate_fidelity(d, u, w, s, st)
      case ('average_gate_infidelity'); call rm_average_gate_infidelity(d, u, w, s, st)
      case ('frobenius_distance'); call rm_frobenius_distance(d, u, w, s, st)
      case default; call rm_phase_invariant_distance(d, u, w, s, st)
      end select
      if (fname /= 'trace_overlap') then
        out(1) = s; m = 1
      end if
    case default
      st = -1
    end select
  end subroutine run

  subroutine get_mat(d, v, a)
    integer, intent(in) :: d
    real(dp), intent(in) :: v(:)
    complex(dp), intent(out) :: a(:, :)
    integer :: i, j, kk
    do i = 1, d
      do j = 1, d
        kk = 2 * ((i - 1) * d + j - 1)
        a(i, j) = cmplx(v(kk + 1), v(kk + 2), dp)
      end do
    end do
  end subroutine get_mat

  subroutine put_rows(a, out, m)
    real(dp), intent(in) :: a(:, :)
    real(dp), intent(inout) :: out(:)
    integer, intent(inout) :: m
    integer :: i, j
    do i = 1, size(a, 1)
      do j = 1, size(a, 2)
        m = m + 1
        out(m) = a(i, j)
      end do
    end do
  end subroutine put_rows

  subroutine put2(a, out, m)
    complex(dp), intent(in) :: a(:, :)
    real(dp), intent(inout) :: out(:)
    integer, intent(inout) :: m
    integer :: i, j
    do i = 1, size(a, 1)
      do j = 1, size(a, 2)
        out(m + 1) = real(a(i, j), dp); out(m + 2) = aimag(a(i, j)); m = m + 2
      end do
    end do
  end subroutine put2

  subroutine put4(a, out, m)
    complex(dp), intent(in) :: a(:, :)
    real(dp), intent(inout) :: out(:)
    integer, intent(out) :: m
    m = 0
    call put2(a, out, m)
  end subroutine put4

end program replay_test
