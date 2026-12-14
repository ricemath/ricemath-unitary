package main;
use strict;
use warnings;
use FindBin qw($Bin);
use Test2::V0;
use lib "$Bin/../lib", "$Bin/lib";
use Replay qw(read_rows replay_row function_names);

my $path = $ENV{RICEMATH_UNITARY_RESULTS};
plan( skip_all => 'repository checkout required' )
    if ( !defined $path || $path eq q{} ) && !-e "$Bin/../../.git";
die "RICEMATH_UNITARY_RESULTS must name the native replay file\n"
    if !defined $path || $path eq q{};

# Given the native result stream, every R line must replay with equal status, bits and field.
my ( $end, @rows ) = read_rows($path);
my @differences = grep { $_ ne q{} } map { replay_row($_) } @rows;
my @first       = @differences > 10 ? @differences[ 0 .. 9 ] : @differences;

is( scalar @differences, 0, 'every R line has the same status, bits and detail field' )
    or diag( join "\n", @first );
note(
    'replayed ' . scalar(@rows) . ' R lines, END ' . $end . ', ' . @differences . ' differences' );
note($_) for @first;

# Given the file, when counted, then the R count equals END and every function has a line.
is( scalar @rows, $end, 'the R count equals END' );
my %count;
$count{ $_->[1] }++ for @rows;
note( join q{ }, map {"$_=$count{$_}"} sort keys %count );
my %seen = map { $_->[2] => 1 } @rows;
is( [ grep { !$seen{$_} } function_names() ], [], 'every function has a line' );
is( [ sort keys %seen ], [ function_names() ],    'no line names an unknown function' );

done_testing;

1;
