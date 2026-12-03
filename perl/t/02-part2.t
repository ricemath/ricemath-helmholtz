package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Helmholtz ();

# Given the part 2 API, when loaded, then both precisions are exported.
is scalar @Math::RiceMath::Helmholtz::EXPORT_OK, 40, 'forty numerical exports';
for my $name (@Math::RiceMath::Helmholtz::EXPORT_OK) {
    ok( Math::RiceMath::Helmholtz->can($name), "$name callable" );
}
done_testing;
1;
