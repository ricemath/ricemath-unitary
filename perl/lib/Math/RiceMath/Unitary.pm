package Math::RiceMath::Unitary;
use strict;
use warnings;
use Exporter 'import';
use Carp qw(croak);
use Math::RiceMath::Unitary::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [ 'weyl_chamber',       'rm_unitary_weyl_chamber',       'phases:R4',              'Chamber' ],
    [ 'zxz_angles',         'rm_unitary_zxz_angles',         'u:Mat2',                 'Euler' ],
    [ 'xyx_angles',         'rm_unitary_xyx_angles',         'u:Mat2',                 'Euler' ],
    [ 'xzx_angles',         'rm_unitary_xzx_angles',         'u:Mat2',                 'Euler' ],
    [ 'yzy_angles',         'rm_unitary_yzy_angles',         'u:Mat2',                 'Euler' ],
    [ 'zyz_angles',         'rm_unitary_zyz_angles',         'u:Mat2',                 'Euler' ],
    [ 'u3_angles',          'rm_unitary_u3_angles',          'u:Mat2',                 'Euler' ],
    [ 'zsx_angles',         'rm_unitary_zsx_angles',         'u:Mat2',                 'R4' ],
    [ 'psx_angles',         'rm_unitary_psx_angles',         'u:Mat2',                 'R4' ],
    [ 'rx',                 'rm_unitary_rx',                 'theta:T',                'Mat2' ],
    [ 'ry',                 'rm_unitary_ry',                 'theta:T',                'Mat2' ],
    [ 'rz',                 'rm_unitary_rz',                 'theta:T',                'Mat2' ],
    [ 'u3',                 'rm_unitary_u3',                 'theta:T phi:T lambda:T', 'Mat2' ],
    [ 'canonical_gate',     'rm_unitary_canonical_gate',     'a:T b:T c:T',            'Mat4' ],
    [ 'kron',               'rm_unitary_kron',               'a:Mat2 b:Mat2',          'Mat4' ],
    [ 'rxx',                'rm_unitary_rxx',                'theta:T',                'Mat4' ],
    [ 'ryy',                'rm_unitary_ryy',                'theta:T',                'Mat4' ],
    [ 'rzz',                'rm_unitary_rzz',                'theta:T',                'Mat4' ],
    [ 'cphase',             'rm_unitary_cphase',             'phi:T',                  'Mat4' ],
    [ 'fsim',               'rm_unitary_fsim',               'theta:T phi:T',          'Mat4' ],
    [ 'controlled',         'rm_unitary_controlled',         'u:Mat2',                 'Mat4' ],
    [ 'makhlin_invariants', 'rm_unitary_makhlin_invariants', 'u:Mat4',                 'R3' ],
    [ 'makhlin_from_weyl',  'rm_unitary_makhlin_from_weyl',  'c:R3',                   'R3' ],
    [ 'entangling_power_from_weyl', 'rm_unitary_entangling_power_from_weyl', 'c:R3',   'T' ],
    [ 'entangling_power',           'rm_unitary_entangling_power',           'u:Mat4', 'T' ],
    [ 'locally_equivalent', 'rm_unitary_locally_equivalent', 'u:Mat4 v:Mat4 tol:T',    'Bool' ],
    [ 'kron_factor',        'rm_unitary_kron_factor',        'u:Mat4',                 'Local' ],
    [ 'operator_schmidt_from_weyl', 'rm_unitary_operator_schmidt_from_weyl', 'c:R3',   'R4' ],
    [   'operator_entanglement_from_weyl', 'rm_unitary_operator_entanglement_from_weyl', 'c:R3',
        'T'
    ],
    [ 'operator_entanglement', 'rm_unitary_operator_entanglement', 'u:Mat4', 'T' ],
);

sub abi_type {
    my ( $type, $scalar, $bits ) = @_;
    return $scalar . '*'                            if $type eq 'T';
    return 'sint32*'                                if $type eq 'Bool';
    return $scalar . '[' . substr( $type, 1 ) . ']' if $type =~ m{\AR[34]\z}x;
    return 'record(Math::RiceMath::Unitary::FFI::' . $type . $bits . ')*';
}

sub result_fields {
    my ($type) = @_;
    return qw(theta phi lambda phase)  if $type eq 'Euler';
    return qw(theta raw c moves count) if $type eq 'Chamber';
    return qw(phase a b)               if $type eq 'Local';
    return 'm';
}

sub bind_call {
    my ( $row,  $suffix, $scalar, $bits ) = @_;
    my ( $name, $cname,  $args,   $out )  = @{$row};
    my @args  = map { [ split /:/x, $_ ] } split m{\s+}x, $args;
    my @types = map { $_->[1] eq 'T' ? $scalar : abi_type( $_->[1], $scalar, $bits ) } @args;
    my $call;
    return sub {
        $call //= Math::RiceMath::Unitary::FFI::instance()->function(
            $cname . $suffix,
            [   @types, abi_type( $out, $scalar, $bits ),
                'record(Math::RiceMath::Unitary::FFI::Detail)*'
            ],
            'sint32'
        );
        my @values = @_;
        croak "$name expects " . scalar(@args) . " arguments" if @values != @args;
        for my $i ( 0 .. $#args ) {
            my $type = $args[$i][1];
            if ( $type =~ m{\AMat[24]\z}x ) {
                my $class  = 'Math::RiceMath::Unitary::FFI::' . $type . $bits;
                my $data   = $values[$i];
                my $length = $type eq 'Mat2' ? 8 : 32;
                croak "$name: $args[$i][0] requires $length scalars"
                    if ref($data) ne 'HASH'
                    || ref( $data->{m} ) ne 'ARRAY'
                    || @{ $data->{m} } != $length;
                $values[$i] = $class->new( m => $data->{m} );
            }
            elsif ( $type =~ m{\AR([34])\z}x ) {
                croak "$name: $args[$i][0] requires $1 scalars"
                    if ref( $values[$i] ) ne 'ARRAY' || @{ $values[$i] } != $1;
            }
        }
        my $class     = 'Math::RiceMath::Unitary::FFI::' . $out . $bits;
        my $is_struct = $out                            !~ m{\A(?:R[34]|T|Bool)\z}x;
        my $value     = $is_struct ? $class->new : $out =~ m{\AR([34])\z}x ? [ (0) x $1 ] : [0];
        my $detail    = Math::RiceMath::Unitary::FFI::Detail->new;
        my $status    = $call->call( @values, $value, $detail );
        croak( Math::RiceMath::Unitary::Error->from_detail( $status, $detail ) ) if $status;
        return { map { $_ => $value->$_() } result_fields($out) }                if $is_struct;
        return $value if $out =~ m{\AR[34]\z}x;
        return $value->[0];
    };
}
for my $row (@table) {
    for my $precision ( [ '', 'double', 64 ], [ '_f32', 'float', 32 ] ) {
        my $name = $row->[0] . $precision->[0];

        # Symbolic references install only the names in the fixed binding table.
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- fixed public symbol table
        no strict 'refs';
        *{$name} = bind_call( $row, @{$precision} );
        push @EXPORT_OK, $name;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Unitary - Perl binding of the ricemath-unitary C library

=head1 SYNOPSIS

    use Math::RiceMath::Unitary qw(rx zyz_angles);
    my $angles = zyz_angles(rx(0.5));

=head1 DESCRIPTION

Functions are optional exports. Every function has an _f32 twin. Angles use radians.
Matrices are hash references with m containing row-major interleaved real and
imaginary scalars (8 for Mat2, 32 for Mat4). Arrays are array references.
Euler, chamber and local results are hash references with the C field names;
local a and b are interleaved scalar arrays. Chamber moves are 30 integer slots,
three per move; count gives the used moves. Scalar and boolean results are numbers.
RICEMATH_UNITARY_LIB selects a library path; otherwise the repository release
library is loaded. Each call creates its own result and error detail records.

=head1 FUNCTIONS

=head2 weyl_chamber / weyl_chamber_f32

C<weyl_chamber(phases)> returns Chamber.

=head2 zxz_angles / zxz_angles_f32

C<zxz_angles(u)> returns Euler.

=head2 xyx_angles / xyx_angles_f32

C<xyx_angles(u)> returns Euler.

=head2 xzx_angles / xzx_angles_f32

C<xzx_angles(u)> returns Euler.

=head2 yzy_angles / yzy_angles_f32

C<yzy_angles(u)> returns Euler.

=head2 zyz_angles / zyz_angles_f32

C<zyz_angles(u)> returns Euler.

=head2 u3_angles / u3_angles_f32

C<u3_angles(u)> returns Euler.

=head2 zsx_angles / zsx_angles_f32

C<zsx_angles(u)> returns R4.

=head2 psx_angles / psx_angles_f32

C<psx_angles(u)> returns R4.

=head2 rx / rx_f32

C<rx(theta)> returns Mat2.

=head2 ry / ry_f32

C<ry(theta)> returns Mat2.

=head2 rz / rz_f32

C<rz(theta)> returns Mat2.

=head2 u3 / u3_f32

C<u3(theta, phi, lambda)> returns Mat2.

=head2 canonical_gate / canonical_gate_f32

C<canonical_gate(a, b, c)> returns Mat4.

=head2 kron / kron_f32

C<kron(a, b)> returns Mat4.

=head2 rxx / rxx_f32

C<rxx(theta)> returns Mat4.

=head2 ryy / ryy_f32

C<ryy(theta)> returns Mat4.

=head2 rzz / rzz_f32

C<rzz(theta)> returns Mat4.

=head2 cphase / cphase_f32

C<cphase(phi)> returns Mat4.

=head2 fsim / fsim_f32

C<fsim(theta, phi)> returns Mat4.

=head2 controlled / controlled_f32

C<controlled(u)> returns Mat4.

=head2 makhlin_invariants / makhlin_invariants_f32

C<makhlin_invariants(u)> returns R3.

=head2 makhlin_from_weyl / makhlin_from_weyl_f32

C<makhlin_from_weyl(c)> returns R3.

=head2 entangling_power_from_weyl / entangling_power_from_weyl_f32

C<entangling_power_from_weyl(c)> returns T.

=head2 entangling_power / entangling_power_f32

C<entangling_power(u)> returns T.

=head2 locally_equivalent / locally_equivalent_f32

C<locally_equivalent(u, v, tol)> returns Bool.

=head2 kron_factor / kron_factor_f32

C<kron_factor(u)> returns Local.

=head2 operator_schmidt_from_weyl / operator_schmidt_from_weyl_f32

C<operator_schmidt_from_weyl(c)> returns R4.

=head2 operator_entanglement_from_weyl / operator_entanglement_from_weyl_f32

C<operator_entanglement_from_weyl(c)> returns T.

=head2 operator_entanglement / operator_entanglement_f32

C<operator_entanglement(u)> returns T.

=head1 ERRORS

C<Math::RiceMath::Unitary::Error> objects stringify to the C error message.
Subclasses are InvalidInput, NoValue, NullPointer, Panic and UnknownError.
Access status, kind, kind_name, field, reason and zero-based position with methods.
Only numeric fields marked by the C detail set bits are defined. LibraryNotFound
names the environment path and repository fallback. Bad Perl shapes throw before FFI.

=head1 LICENSE

MIT OR Apache-2.0

=cut
