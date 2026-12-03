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
    [ 'operator_entanglement', 'rm_unitary_operator_entanglement', 'u:Mat4',           'T' ],
    [ 'unitarity_defect',      'rm_unitary_unitarity_defect',      'd:Size u:Slice',   'T' ],
    [ 'trace_overlap',      'rm_unitary_trace_overlap',      'd:Size u:Slice v:Slice', 'Complex' ],
    [ 'frobenius_distance', 'rm_unitary_frobenius_distance', 'd:Size u:Slice v:Slice', 'T' ],
    [   'phase_invariant_distance', 'rm_unitary_phase_invariant_distance',
        'd:Size u:Slice v:Slice',   'T'
    ],
    [   'diamond_distance_from_phases', 'rm_unitary_diamond_distance_from_phases',
        'phases:Phases',                'T'
    ],
    [ 'diamond_distance_one_qubit', 'rm_unitary_diamond_distance_one_qubit', 'u:Mat2 v:Mat2', 'T' ],
    [ 'canonical_overlap',          'rm_unitary_canonical_overlap', 'c:R3 e:R3', 'Complex' ],
    [ 'canonical_process_fidelity', 'rm_unitary_canonical_process_fidelity', 'c:R3 e:R3', 'T' ],
    [   'canonical_average_gate_infidelity', 'rm_unitary_canonical_average_gate_infidelity',
        'c:R3 e:R3',                         'T'
    ],
    [ 'process_fidelity',      'rm_unitary_process_fidelity',      'd:Size u:Slice v:Slice', 'T' ],
    [ 'average_gate_fidelity', 'rm_unitary_average_gate_fidelity', 'd:Size u:Slice v:Slice', 'T' ],
    [   'average_gate_infidelity', 'rm_unitary_average_gate_infidelity',
        'd:Size u:Slice v:Slice',  'T'
    ],
    [ 'special_unitary',         'rm_unitary_special_unitary',         'u:Mat4',       'Special' ],
    [ 'magic_basis',             'rm_unitary_magic_basis',             'u:Mat4',       'Mat4' ],
    [ 'from_magic_basis',        'rm_unitary_from_magic_basis',        'y:Mat4',       'Mat4' ],
    [ 'symmetric_unitary_eigen', 'rm_unitary_symmetric_unitary_eigen', 'm:Mat4',       'Eigen' ],
    [ 'kak_decompose',           'rm_unitary_kak_decompose',           'u:Mat4',       'Kak' ],
    [ 'three_cnot_angles',       'rm_unitary_three_cnot_angles',       'c:R3',         'R3' ],
    [ 'three_cnot_circuit',      'rm_unitary_three_cnot_circuit',      'angles:R3',    'Mat4' ],
    [ 'synthesize',              'rm_unitary_synthesize',              'u:Mat4',       'Mat4' ],
    [ 'weyl_coordinates',        'rm_unitary_weyl_coordinates',        'u:Mat4',       'R3' ],
    [ 'mirror_weyl_coordinates', 'rm_unitary_mirror_weyl_coordinates', 'u:Mat4',       'R3' ],
    [ 'mirror_from_weyl',        'rm_unitary_mirror_from_weyl',        'c:R3',         'R3' ],
    [ 'cnot_count_from_weyl',    'rm_unitary_cnot_count_from_weyl',    'c:R3 tol:T',   'Count' ],
    [ 'cnot_count',              'rm_unitary_cnot_count',              'u:Mat4 tol:T', 'Count' ],
    [ 'is_perfect_entangler',    'rm_unitary_is_perfect_entangler',    'c:R3',         'Bool' ],
);

sub abi_type {
    my ( $type, $scalar, $bits ) = @_;
    return $scalar . '*'                            if $type eq 'T';
    return 'size_t'                                 if $type eq 'Size';
    return 'uint32*'                                if $type eq 'Count';
    return ( $scalar . '[]', 'size_t' )             if $type eq 'Slice' || $type eq 'Phases';
    return 'sint32*'                                if $type eq 'Bool';
    return $scalar . '[' . substr( $type, 1 ) . ']' if $type =~ m{\AR[34]\z}x;
    return 'record(Math::RiceMath::Unitary::FFI::' . $type . $bits . ')*';
}

sub result_fields {
    my ($type) = @_;
    return qw(theta phi lambda phase)  if $type eq 'Euler';
    return qw(theta raw c moves count) if $type eq 'Chamber';
    return qw(phase a b)               if $type eq 'Local';
    return qw(re im)                   if $type eq 'Complex';
    return qw(phases o)                if $type eq 'Eigen';
    return qw(phase a0 a1 c b0 b1)     if $type eq 'Kak';
    return 'm';
}

sub input_values {
    my ( $name, $args, @values ) = @_;
    my @converted;
    for my $i ( 0 .. $#{$args} ) {
        my $type = $args->[$i][1];
        if ( $type eq 'Slice' || $type eq 'Phases' ) {
            my $data = $values[$i];
            croak "$name: $args->[$i][0] requires an array"
                if ref($data) ne 'ARRAY' || ( $type eq 'Slice' && @{$data} % 2 );
            push @converted, $data, scalar( @{$data} ) / ( $type eq 'Slice' ? 2 : 1 );
        }
        else { push @converted, $values[$i]; }
    }
    return @converted;
}

sub record_values {
    my ($name, $args, $bits, @values) = @_;
        for my $i ( 0 .. $#args ) {
            my $type = $args->[$i][1];
            if ( $type =~ m{\AMat[24]\z}x ) {
                my $class  = 'Math::RiceMath::Unitary::FFI::' . $type . $bits;
                my $data   = $values[$i];
                my $length = $type eq 'Mat2' ? 8 : 32;
                croak "$name: $args->[$i][0] requires $length scalars"
                    if ref($data) ne 'HASH'
                    || ref( $data->{m} ) ne 'ARRAY'
                    || @{ $data->{m} } != $length;
                $values[$i] = $class->new( m => $data->{m} );
            }
            elsif ( $type =~ m{\AR([34])\z}x ) {
                croak "$name: $args->[$i][0] requires $1 scalars"
                    if ref( $values[$i] ) ne 'ARRAY' || @{ $values[$i] } != $1;
            }
        }
    return @values;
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
            [   @types,
                (   $out eq 'Special'
                    ? ( abi_type( 'Mat4', $scalar, $bits ), $scalar . '*' )
                    : abi_type( $out, $scalar, $bits )
                ),
                'record(Math::RiceMath::Unitary::FFI::Detail)*'
            ],
            'sint32'
        );
        my @values = @_;
        croak "$name expects " . scalar(@args) . " arguments" if @values != @args;
        @values = record_values($name, \@args, $bits, @values);
        my $class     = 'Math::RiceMath::Unitary::FFI::' . $out . $bits;
        my $is_struct = $out                            !~ m{\A(?:R[34]|T|Bool|Count|Special)\z}x;
        my $value     = $is_struct ? $class->new : $out =~ m{\AR([34])\z}x ? [ (0) x $1 ] : [0];
        my $detail    = Math::RiceMath::Unitary::FFI::Detail->new;
        my $phase     = [0];
        $value = ( 'Math::RiceMath::Unitary::FFI::Mat4' . $bits )->new if $out eq 'Special';
        my @outputs = $out eq 'Special' ? ( $value, $phase ) : ($value);
        my $status  = $call->call( input_values( $name, \@args, @values ), @outputs, $detail );
        croak( Math::RiceMath::Unitary::Error->from_detail( $status, $detail ) ) if $status;
        return { x => { m => $value->m }, g => $phase->[0] }      if $out eq 'Special';
        return { map { $_ => $value->$_() } result_fields($out) } if $is_struct;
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
Complex results have re and im. Eigen results have phases and o (16 reals).
KAK results have phase, a0, a1, c, b0, b1; matrix fields are scalar arrays.
Special results have x (a matrix hash) and g (phase in radians). Slice inputs
are arrays of interleaved scalars; phases accepts 1 to 16 real values.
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

=head2 unitarity_defect / unitarity_defect_f32

C<unitarity_defect(d, u)> returns T.

=head2 trace_overlap / trace_overlap_f32

C<trace_overlap(d, u, v)> returns Complex.

=head2 frobenius_distance / frobenius_distance_f32

C<frobenius_distance(d, u, v)> returns T.

=head2 phase_invariant_distance / phase_invariant_distance_f32

C<phase_invariant_distance(d, u, v)> returns T.

=head2 diamond_distance_from_phases / diamond_distance_from_phases_f32

C<diamond_distance_from_phases(phases)> returns T.

=head2 diamond_distance_one_qubit / diamond_distance_one_qubit_f32

C<diamond_distance_one_qubit(u, v)> returns T.

=head2 canonical_overlap / canonical_overlap_f32

C<canonical_overlap(c, e)> returns Complex.

=head2 canonical_process_fidelity / canonical_process_fidelity_f32

C<canonical_process_fidelity(c, e)> returns T.

=head2 canonical_average_gate_infidelity / canonical_average_gate_infidelity_f32

C<canonical_average_gate_infidelity(c, e)> returns T.

=head2 process_fidelity / process_fidelity_f32

C<process_fidelity(d, u, v)> returns T.

=head2 average_gate_fidelity / average_gate_fidelity_f32

C<average_gate_fidelity(d, u, v)> returns T.

=head2 average_gate_infidelity / average_gate_infidelity_f32

C<average_gate_infidelity(d, u, v)> returns T.

=head2 special_unitary / special_unitary_f32

C<special_unitary(u)> returns Special.

=head2 magic_basis / magic_basis_f32

C<magic_basis(u)> returns Mat4.

=head2 from_magic_basis / from_magic_basis_f32

C<from_magic_basis(y)> returns Mat4.

=head2 symmetric_unitary_eigen / symmetric_unitary_eigen_f32

C<symmetric_unitary_eigen(m)> returns Eigen.

=head2 kak_decompose / kak_decompose_f32

C<kak_decompose(u)> returns Kak.

=head2 three_cnot_angles / three_cnot_angles_f32

C<three_cnot_angles(c)> returns R3.

=head2 three_cnot_circuit / three_cnot_circuit_f32

C<three_cnot_circuit(angles)> returns Mat4.

=head2 synthesize / synthesize_f32

C<synthesize(u)> returns Mat4.

=head2 weyl_coordinates / weyl_coordinates_f32

C<weyl_coordinates(u)> returns R3.

=head2 mirror_weyl_coordinates / mirror_weyl_coordinates_f32

C<mirror_weyl_coordinates(u)> returns R3.

=head2 mirror_from_weyl / mirror_from_weyl_f32

C<mirror_from_weyl(c)> returns R3.

=head2 cnot_count_from_weyl / cnot_count_from_weyl_f32

C<cnot_count_from_weyl(c, tol)> returns Count.

=head2 cnot_count / cnot_count_f32

C<cnot_count(u, tol)> returns Count.

=head2 is_perfect_entangler / is_perfect_entangler_f32

C<is_perfect_entangler(c)> returns Bool.

=head1 ERRORS

C<Math::RiceMath::Unitary::Error> objects stringify to the C error message.
Subclasses are InvalidInput, NoValue, NullPointer, Panic and UnknownError.
Access status, kind, kind_name, field, reason and zero-based position with methods.
Only numeric fields marked by the C detail set bits are defined. LibraryNotFound
names the environment path and repository fallback. Bad Perl shapes throw before FFI.

=head1 LICENSE

MIT OR Apache-2.0

=cut
