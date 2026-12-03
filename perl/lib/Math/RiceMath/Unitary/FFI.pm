## no critic (Modules::ProhibitMultiplePackages) -- ABI record classes belong to this internal loader.
package Math::RiceMath::Unitary::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Unitary::Error;
our $FFI;

sub instance {
    return $FFI if $FFI;
    my $root = dirname( dirname( dirname( dirname( dirname( dirname( abs_path(__FILE__) ) ) ) ) ) );
    my $fallback = File::Spec->rel2abs(
        "$root/target/release/libricemath_unitary_capi" . ( $^O eq 'darwin' ? '.dylib' : '.so' ) );
    my $path = $ENV{RICEMATH_UNITARY_LIB} // $fallback;
    if ( !-f $path ) {
        Math::RiceMath::Unitary::Error::LibraryNotFound->throw(
            { message => "Library missing: RICEMATH_UNITARY_LIB=$path; fallback=$fallback" } );
    }
    return $FFI = FFI::Platypus->new( api => 2, lib => $path );
}

package Math::RiceMath::Unitary::FFI::Mat264;
use FFI::Platypus::Record;
record_layout_1( 'double[8]' => 'm' );

package Math::RiceMath::Unitary::FFI::Mat464;
use FFI::Platypus::Record;
record_layout_1( 'double[32]' => 'm' );

package Math::RiceMath::Unitary::FFI::Euler64;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'theta',
    'double' => 'phi',
    'double' => 'lambda',
    'double' => 'phase'
);

package Math::RiceMath::Unitary::FFI::Chamber64;
use FFI::Platypus::Record;
record_layout_1(
    'double[4]'  => 'theta',
    'double[3]'  => 'raw',
    'double[3]'  => 'c',
    'sint32[30]' => 'moves',
    'uint32'     => 'count'
);

package Math::RiceMath::Unitary::FFI::Local64;
use FFI::Platypus::Record;
record_layout_1( 'double' => 'phase', 'double[8]' => 'a', 'double[8]' => 'b' );

package Math::RiceMath::Unitary::FFI::Mat232;
use FFI::Platypus::Record;
record_layout_1( 'float[8]' => 'm' );

package Math::RiceMath::Unitary::FFI::Mat432;
use FFI::Platypus::Record;
record_layout_1( 'float[32]' => 'm' );

package Math::RiceMath::Unitary::FFI::Euler32;
use FFI::Platypus::Record;
record_layout_1( 'float' => 'theta', 'float' => 'phi', 'float' => 'lambda', 'float' => 'phase' );

package Math::RiceMath::Unitary::FFI::Chamber32;
use FFI::Platypus::Record;
record_layout_1(
    'float[4]'   => 'theta',
    'float[3]'   => 'raw',
    'float[3]'   => 'c',
    'sint32[30]' => 'moves',
    'uint32'     => 'count'
);

package Math::RiceMath::Unitary::FFI::Local32;
use FFI::Platypus::Record;
record_layout_1( 'float' => 'phase', 'float[8]' => 'a', 'float[8]' => 'b' );

package Math::RiceMath::Unitary::FFI::Complex64;
use FFI::Platypus::Record;
record_layout_1( 'double' => 're', 'double' => 'im' );

package Math::RiceMath::Unitary::FFI::Eigen64;
use FFI::Platypus::Record;
record_layout_1( 'double[4]' => 'phases', 'double[16]' => 'o' );

package Math::RiceMath::Unitary::FFI::Kak64;
use FFI::Platypus::Record;
record_layout_1(
    'double'    => 'phase',
    'double[8]' => 'a0',
    'double[8]' => 'a1',
    'double[3]' => 'c',
    'double[8]' => 'b0',
    'double[8]' => 'b1'
);

package Math::RiceMath::Unitary::FFI::Complex32;
use FFI::Platypus::Record;
record_layout_1( 'float' => 're', 'float' => 'im' );

package Math::RiceMath::Unitary::FFI::Eigen32;
use FFI::Platypus::Record;
record_layout_1( 'float[4]' => 'phases', 'float[16]' => 'o' );

package Math::RiceMath::Unitary::FFI::Kak32;
use FFI::Platypus::Record;
record_layout_1(
    'float'    => 'phase',
    'float[8]' => 'a0',
    'float[8]' => 'a1',
    'float[3]' => 'c',
    'float[8]' => 'b0',
    'float[8]' => 'b1'
);

package Math::RiceMath::Unitary::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    'sint32'      => 'code',
    'uint32'      => 'set',
    'uint64'      => 'expected',
    'uint64'      => 'found',
    'uint64'      => 'index',
    'double'      => 'expected_value',
    'double'      => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);
1;
__END__
=head1 NAME

Math::RiceMath::Unitary::FFI - Internal ABI loader and records

=head1 DESCRIPTION

Loads RICEMATH_UNITARY_LIB or the repository release library. Numeric arrays
in records store contiguous C scalars; matrices interleave real and imaginary parts.

=cut
