package Math::RiceMath::Unitary::Error;
use strict;
use warnings;
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
sub throw { my ($class, $fields) = @_; die bless $fields, $class; }
sub from_detail {
    my ($class, $status, $d) = @_;
    my @classes = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);
    my @names = qw(ok invalid_input no_value null_pointer panic unknown_error);
    my $kind = $status & 255;
    my %fields = (status => $status, kind => $kind, kind_name => $names[$kind] // 'unknown', field => $d->field, reason => $d->reason, position => $status >= 256 ? int($status / 256) - 1 : undef);
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $d->$name() if $d->set & $bit;
        $bit *= 2;
    }
    $fields{message} = "$fields{kind_name}: $fields{field}: $fields{reason}";
    return bless \%fields, $class . '::' . ($classes[$kind] // 'UnknownError');
}
sub status { return $_[0]->{status}; }
sub kind { return $_[0]->{kind}; }
sub kind_name { return $_[0]->{kind_name}; }
sub field { return $_[0]->{field}; }
sub reason { return $_[0]->{reason}; }
sub position { return $_[0]->{position}; }
sub expected { return $_[0]->{expected}; }
sub found { return $_[0]->{found}; }
sub index { return $_[0]->{index}; }
sub expected_value { return $_[0]->{expected_value}; }
sub found_value { return $_[0]->{found_value}; }
package Math::RiceMath::Unitary::Error::InvalidInput;
our @ISA = ('Math::RiceMath::Unitary::Error');
package Math::RiceMath::Unitary::Error::NoValue;
our @ISA = ('Math::RiceMath::Unitary::Error');
package Math::RiceMath::Unitary::Error::NullPointer;
our @ISA = ('Math::RiceMath::Unitary::Error');
package Math::RiceMath::Unitary::Error::Panic;
our @ISA = ('Math::RiceMath::Unitary::Error');
package Math::RiceMath::Unitary::Error::UnknownError;
our @ISA = ('Math::RiceMath::Unitary::Error');
package Math::RiceMath::Unitary::Error::LibraryNotFound;
our @ISA = ('Math::RiceMath::Unitary::Error');
1;
__END__
=head1 NAME

Math::RiceMath::Unitary::Error - Structured C library errors

=head1 DESCRIPTION

Errors stringify to their message. Accessors expose status, kind, kind_name,
field, reason and position. Numeric accessors return undef unless the C detail
marks the corresponding number as present. Positions are zero-based or undef.
Subclasses are InvalidInput, NoValue, NullPointer, Panic, UnknownError and
LibraryNotFound in this namespace. Each call owns its detail record.

=cut
