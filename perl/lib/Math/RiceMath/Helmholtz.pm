package Math::RiceMath::Helmholtz;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Helmholtz - Helmholtz energy equations of state over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Helmholtz ();

    print "version $Math::RiceMath::Helmholtz::VERSION\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Later releases of the dist add the functions to C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
