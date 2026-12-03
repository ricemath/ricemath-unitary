package Math::RiceMath::Unitary;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';

our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Unitary - Perl binding of the ricemath-unitary C library

=head1 SYNOPSIS

    use Math::RiceMath::Unitary ();

    print "version $Math::RiceMath::Unitary::VERSION\n";

=head1 DESCRIPTION

This module binds the C library that the C<capi/> crate of the ricemath-unitary
repository builds. It uses L<FFI::Platypus> and needs no C compiler.
This release is the package skeleton: it exports no function yet.
Later releases add the functions through C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
