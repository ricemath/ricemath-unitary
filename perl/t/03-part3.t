package main;
use strict;
use warnings;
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
done_testing;
1;
