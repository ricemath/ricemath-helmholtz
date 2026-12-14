package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();

# The test runs from the repository root (prove -I perl/lib -r perl/t) or from perl/.
my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir,     File::Spec->updir );

# Every file of perl/, as a path relative to perl/ with forward slashes.
my @files;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $rel = File::Spec->abs2rel( $_, $perl_dir );
            $rel =~ s{\\}{/}gxms;
            return if $rel =~ m{\A blib/}xms;
            return if $rel =~ /\A (?:Makefile|pm_to_blib) \z/xms;
            return if $rel =~ /\A (?:MY)?META \. (?:yml|json) \z/xms;
            push @files, $rel;
            return;
        },
    },
    $perl_dir,
);
@files = sort @files;

my @manifest;
my $manifest_path = File::Spec->catfile( $perl_dir, 'MANIFEST' );
open my $fh, '<', $manifest_path or croak "cannot open $manifest_path: $!";
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line !~ /\S/xms;
    my ($entry) = split /\s+/xms, $line;
    push @manifest, $entry;
}
close $fh or croak "cannot close $manifest_path: $!";
my %in_manifest = map { $_ => 1 } @manifest;

for my $file (@files) {
    ok( $in_manifest{$file}, "$file is in MANIFEST" );
}
for my $entry (@manifest) {
    ok( -f File::Spec->catfile( $perl_dir, $entry ), "MANIFEST line $entry exists" );
}

# $VERSION equals the version of Cargo.toml.
my $cargo = File::Spec->catfile( $root, 'Cargo.toml' );
require Math::RiceMath::Helmholtz;
if ( -f $cargo ) {
    open my $cfh, '<', $cargo or croak "cannot open $cargo: $!";
    my $cargo_version;
    while ( my $line = <$cfh> ) {
        if ( $line =~ /\A version \s* = \s* "([^"]+)"/xms ) {
            $cargo_version = $1;
            last;
        }
    }
    close $cfh or croak "cannot close $cargo: $!";
    my $version = $Math::RiceMath::Helmholtz::VERSION;
    $version =~ s/\A v//xms;
    is( $version, $cargo_version, 'VERSION equals Cargo.toml version' );
}
ok( Math::RiceMath::Helmholtz->can('import'), 'the module loads' );
is( scalar @Math::RiceMath::Helmholtz::EXPORT_OK, 74, 'EXPORT_OK has both precisions' );

done_testing;

1;
