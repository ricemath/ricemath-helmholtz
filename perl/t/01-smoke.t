package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use version                   ();
use File::Spec                ();
use File::Path                qw(make_path);
use File::Temp                qw(tempdir);
use Math::RiceMath::Helmholtz ();

# Given a release version, when checked, then CPAN strict version rules hold.
ok( version::is_strict($Math::RiceMath::Helmholtz::VERSION), 'strict version' );
is( $Math::RiceMath::Helmholtz::VERSION, 'v0.1.1', 'release version' );

# Given each platform, when names are selected, then native suffixes are used.
is( [ Math::RiceMath::Helmholtz::library_names('MSWin32') ],
    [qw(ricemath_helmholtz_capi.dll libricemath_helmholtz_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Helmholtz::library_names('darwin') ],
    ['libricemath_helmholtz_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Helmholtz::library_names('linux') ],
    ['libricemath_helmholtz_capi.so'],
    'Linux name'
);

# Given an explicit missing file, when resolved, then no fallback hides the mistake.
{
    local $ENV{RICEMATH_HELMHOLTZ_LIB} = '/nonexistent/helmholtz-library';
    my $error = dies { Math::RiceMath::Helmholtz::library_path(); };
    isa_ok( $error, ['Math::RiceMath::Helmholtz::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_HELMHOLTZ_LIB/xms, 'override named' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-helmholtz/releases}xms,
        'archive location named'
    );
}
my $temp = tempdir( TMPDIR => 1, CLEANUP => 1 );
my $file = File::Spec->catfile( $temp, 'native-library' );
open my $fh, '>', $file or croak $!;
close $fh or croak $!;
{
    local $ENV{RICEMATH_HELMHOLTZ_LIB} = $file;
    is( Math::RiceMath::Helmholtz::library_path(), $file, 'explicit existing file wins' );
}

# Given two Windows names, when only the second exists, then it remains discoverable.
{
    my @windows = Math::RiceMath::Helmholtz::library_names('MSWin32');
    my $dll     = File::Spec->catfile( $temp, $windows[1] );
    open my $dll_fh, '>', $dll or croak $!;
    close $dll_fh or croak $!;
    is( Math::RiceMath::Helmholtz::first_library( \@windows, $temp ),
        $dll, 'alternate Windows name' );
    my $preferred = File::Spec->catfile( $temp, $windows[0] );
    open my $preferred_fh, '>', $preferred or croak $!;
    close $preferred_fh or croak $!;
    is( Math::RiceMath::Helmholtz::first_library( \@windows, $temp ),
        $preferred, 'first existing Windows name wins' );
}

# Given optional providers and several files, when searched, then precedence is stable.
{
    for my $provider (qw(Alien FFI)) {
        make_path( File::Spec->catdir( $temp, $provider ) );
    }
    my %providers = (
        'Alien/RiceMath.pm' =>
            'package Alien::RiceMath; sub dynamic_libs { return $ENV{HELMHOLTZ_TEST_ALIEN}; } 1;',
        'FFI/CheckLib.pm' =>
            'package FFI::CheckLib; sub find_lib { return $ENV{HELMHOLTZ_TEST_CHECK}; } 1;',
    );
    for my $provider ( sort keys %providers ) {
        open my $provider_fh, '>', File::Spec->catfile( $temp, $provider ) or croak $!;
        print {$provider_fh} $providers{$provider} or croak $!;
        close $provider_fh                         or croak $!;
    }
    local $INC{'Alien/RiceMath.pm'} = undef;
    local $INC{'FFI/CheckLib.pm'}   = undef;
    delete $INC{'Alien/RiceMath.pm'};
    delete $INC{'FFI/CheckLib.pm'};
    local @INC                         = ( $temp, @INC );
    local $ENV{HELMHOLTZ_TEST_ALIEN}   = $file;
    local $ENV{HELMHOLTZ_TEST_CHECK}   = $file;
    local $ENV{RICEMATH_HELMHOLTZ_LIB} = q{};
    is( Math::RiceMath::Helmholtz::library_path(), $file, 'Alien precedes share and system' );
    my $share = File::Spec->catdir( $temp, 'auto', 'share', 'dist', 'Math-RiceMath-Helmholtz' );
    make_path($share);
    my @names  = Math::RiceMath::Helmholtz::library_names($^O);
    my $shared = File::Spec->catfile( $share, $names[0] );
    open my $share_fh, '>', $shared or croak $!;
    close $share_fh or croak $!;
    require FFI::CheckLib;
    local @INC = ($temp);
    local $ENV{HELMHOLTZ_TEST_ALIEN} = '/nonexistent/alien';
    is( Math::RiceMath::Helmholtz::library_path(), $shared, 'share precedes CheckLib' );
    local @INC = ();
    is( Math::RiceMath::Helmholtz::library_path(), $file, 'CheckLib supplies existing file' );
    local $ENV{HELMHOLTZ_TEST_CHECK} = '/nonexistent/checklib';
    local $ENV{LD_LIBRARY_PATH}      = $share;
    local $ENV{DYLD_LIBRARY_PATH}    = $share;
    local $ENV{PATH}                 = $share;
    is( Math::RiceMath::Helmholtz::library_path(), $shared, 'core environment scan' );
    is( Math::RiceMath::Helmholtz::first_library( \@names, '/nonexistent', $share ),
        $shared, 'directory scan skips missing candidates' );
    is( Math::RiceMath::Helmholtz::first_library( \@names, q{}, '/nonexistent' ),
        undef, 'missing candidates return no value' );
}

# Given a native installation, when called, then three public functions work.
my $path;
my $error = dies { $path = Math::RiceMath::Helmholtz::library_path(); };
SKIP: {
    if ($error) {
        isa_ok( $error, ['Math::RiceMath::Helmholtz::Error::LibraryNotFound'] );
        diag "$error";
        skip 'native library is not installed', 3;
    }
    is( Math::RiceMath::Helmholtz::power_terms( [], 1, 1 )->{a}, 0, 'empty residual' );
    is( Math::RiceMath::Helmholtz::ancillary_pressure( [], 300, 1e6, 300 ),
        1e6, 'critical pressure endpoint' );
    is( Math::RiceMath::Helmholtz::surface_tension( [], 400, 300 ), 0, 'empty surface sum' );
}
done_testing;
1;
