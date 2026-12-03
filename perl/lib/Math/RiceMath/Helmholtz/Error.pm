package Math::RiceMath::Helmholtz::Error;
use strict;
use warnings;
use overload q{""} => 'message', fallback => 1;
sub throw { my ($class, %fields) = @_; die bless \%fields, $class; }
sub message { my ($self) = @_; return $self->{message} // join q{: }, $self->{kind_name}, $self->{field}, $self->{reason}; }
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
package Math::RiceMath::Helmholtz::Error::InvalidInput;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::NoValue;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::NoConvergence;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::NullPointer;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::Panic;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::UnknownError;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
package Math::RiceMath::Helmholtz::Error::LibraryNotFound;
our @ISA = ('Math::RiceMath::Helmholtz::Error');
1;
__END__
=head1 NAME

Math::RiceMath::Helmholtz::Error - Structured C library errors

=head1 DESCRIPTION

Exceptions inherit from this class and stringify to their message. Accessors are
C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and zero-based C<position>
(undefined when absent). Numeric C<expected>, C<found>, C<index>,
C<expected_value> and C<found_value> are undefined unless the C detail set bit
is present. C<throw> takes named fields. Each call owns its detail record.

Subclasses are C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>,
C<Panic>, C<UnknownError> and C<LibraryNotFound> under this package.

=cut
