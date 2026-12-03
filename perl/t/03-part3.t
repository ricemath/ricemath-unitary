package main;
use strict;
use warnings;
use Carp qw(croak);
use Digest::SHA qw(sha256_hex);
use POSIX qw(nan);
use FindBin qw($Bin);
use Test2::V0;
use lib "$Bin/../lib";
use Math::RiceMath::Unitary ();
my @names = qw(unitarity_defect trace_overlap frobenius_distance phase_invariant_distance
    diamond_distance_from_phases diamond_distance_one_qubit canonical_overlap
    canonical_process_fidelity canonical_average_gate_infidelity process_fidelity
    average_gate_fidelity average_gate_infidelity special_unitary magic_basis from_magic_basis
    symmetric_unitary_eigen kak_decompose three_cnot_angles three_cnot_circuit synthesize
    weyl_coordinates mirror_weyl_coordinates mirror_from_weyl cnot_count_from_weyl cnot_count
    is_perfect_entangler);
for my $name (@names) {
    for my $suffix ( q{}, "_f32" ) {
        ok( Math::RiceMath::Unitary->can($name . $suffix), "$name$suffix available" );
    }
}

# Given two inputs and both precisions, calls must reproduce one direct Rust-core run.
# Digests below cover every result scalar; f32 values are packed as f, not d.
my %expected = (
# CORE_DIGESTS
);
sub invoke {
    my ($name, @args) = @_;
    return Math::RiceMath::Unitary->can($name)->(@args);
}
sub arguments {
    my ($name, $suffix, $t) = @_;
    my $u = invoke('rx' . $suffix, $t);
    my $v = invoke('ry' . $suffix, $t);
    my $c = [$t, $t/2, $t/4];
    return ([$t,-$t]) if $name eq 'diamond_distance_from_phases';
    return ($u,$v) if $name eq 'diamond_distance_one_qubit';
    return ($c,[0,0,0]) if $name =~ m{\Acanonical_}x;
    return ($c,$t) if $name eq 'cnot_count_from_weyl';
    return ($c) if $name =~ m{\A(?:three_cnot_|mirror_from|is_perfect)}x;
    return (2,$u->{m}) if $name eq 'unitarity_defect';
    return (2,$u->{m},$v->{m}) if $name =~ m{(?:overlap|distance|fidelity)\z}x;
    my $w = invoke('canonical_gate' . $suffix, @{$c});
    return ($w,$t) if $name eq 'cnot_count';
    return (invoke('cphase' . $suffix, $t)) if $name eq 'special_unitary';
    return ($w);
}
sub flatten {
    my ($value) = @_;
    return map {flatten($_)} @{$value} if ref($value) eq 'ARRAY';
    if (ref($value) eq 'HASH') {
        my @keys = exists $value->{x} ? qw(x g)
            : exists $value->{a0} ? qw(phase a0 a1 c b0 b1)
            : exists $value->{phases} ? qw(phases o)
            : exists $value->{re} ? qw(re im) : ('m');
        return map {flatten($value->{$_})} @keys;
    }
    return $value;
}
for my $name (@names) {
    my $bytes = q{};
    for my $suffix (q{}, '_f32') {
        for my $t (0.125,0.5) {
            $bytes .= pack($suffix ? 'f<*' : 'd<*',
                flatten(invoke($name . $suffix, arguments($name,$suffix,$t))));
        }
    }
    is(sha256_hex($bytes),$expected{$name},"$name Rust bits");
}
# Given invalid inputs in each module, calls preserve the C class and detail fields.
for my $suffix (q{}, '_f32') {
    for my $case (
        ['unitarity_defect', [0, []], 'd', 0],
        ['diamond_distance_from_phases', [[nan(0)]], 'phases', 0],
        ['canonical_overlap', [[nan(0),0,0], [0,0,0]], 'c', 0],
        ['special_unitary', [{m => [(0) x 32]}], 'u', 0],
        ['symmetric_unitary_eigen', [{m => [(0) x 32]}], 'm', 0],
        ['kak_decompose', [{m => [(0) x 32]}], 'u', 0],
        ['cnot_count_from_weyl', [[0,0,0], -1], 'tol', 1],
    ) {
        my ($name,$args,$field,$position) = @{$case};
        my $error = dies {invoke($name . $suffix,@{$args})};
        isa_ok($error,['Math::RiceMath::Unitary::Error::InvalidInput']);
        is([$error->status,$error->kind,$error->kind_name,$error->position,$error->field],
            [1+256*($position+1),1,'invalid_input',$position,$field],"$name detail");
        ok(length($error->reason),'C reason preserved');
        is([map {$error->$_()} qw(expected found index expected_value found_value)],
            [(undef) x 5], 'unset numeric fields');
    }
    for my $phases ([], [(0) x 17]) {
        isa_ok(dies {invoke('diamond_distance_from_phases' . $suffix,$phases)},
            ['Math::RiceMath::Unitary::Error::InvalidInput']);
    }
    ok(dies {invoke('trace_overlap' . $suffix,2,[1],[])},'odd complex slice rejected');
    my $error = dies {invoke('process_fidelity' . $suffix,2,[1,0],[1,0])};
    is($error->field,'u','short slice reaches C dimension validation');
}
open my $pod, '<', "$Bin/../lib/Math/RiceMath/Unitary.pm" or croak "POD: $!";
my $text = do {local $/ = undef; <$pod>};
close $pod or croak "POD close: $!";
for my $name (@Math::RiceMath::Unitary::EXPORT_OK) {
    like($text,qr/^=head2\s[^\n]*\b\Q$name\E\b/mx,"$name has POD");
}
done_testing;
1;
