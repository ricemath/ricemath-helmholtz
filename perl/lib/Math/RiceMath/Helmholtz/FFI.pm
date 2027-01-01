package Math::RiceMath::Helmholtz::FFI;
use strict;
use warnings;
use Carp                             qw(carp croak);
use Scalar::Util                     qw(blessed reftype looks_like_number);
use Math::RiceMath::Helmholtz::Error ();
my ( $ffi, %classes, %functions );
my %layouts = (
    pure_critical  => 't_c rho_c',
    gerg_pair      => 'beta_t gamma_t beta_v gamma_v',
    lj_pair        => 'zeta_t zeta_v',
    gerg           => 'n d:uint32 t eta epsilon beta gamma',
    reducing       => 't_r rho_r',
    component      => 'critical:pure_critical ideal:ideal residual:residual',
    departure_pair => 'f power:power[] gerg:gerg[]',
    mixture_values => 'ideal:derivs residual:derivs',
    ancillary      => 'n t',
    planck         => 'v theta',
    ideal_power    => 'n t',
    power          => 'n d:uint32 t l:uint32 gamma',
    gauss          => 'n d:uint32 t eta beta gamma epsilon',
    nonanalytic    => 'n a b beta big_a big_b big_c big_d',
    double_exp     => 'n d:uint32 t ld:uint32 gd lt:uint32 gt',
    ideal          => 'a1 a2 c power:ideal_power[] planck:planck[]',
    residual       => 'power:power[] gauss:gauss[] nonanalytic:nonanalytic[]',
    fluid          =>
        't_red rho_red r molar_mass t_crit p_crit rho_crit rho_max ideal:ideal residual:residual',
    derivs            => 'a a_d a_t a_dd a_dt a_tt',
    spinodal          => 'rho_v rho_l',
    saturation        => 't rho_l rho_v iterations:uint32',
    state             => 'p z u h s a g cv cp w dp_drho dp_dt ln_phi',
    state_derived     => 'kappa_t alpha_p mu_jt kappa_s gamma kappa_isentropic',
    saturation_t      => 'p rho_l rho_v iterations:uint32',
    vaporization      => 'sat:saturation_t dh ds dp_dt',
    saturation_slopes => 'vap:vaporization drho_l_dt drho_v_dt dh_l_dt dh_v_dt c_sat_l c_sat_v',
    flash             => 'phase:sint32 rho state:state',
    px_flash          => 't rho quality',
    quality_flash     => 't p rho_l rho_v rho u h s',
    density_flash     => 'phase:sint32 quality state:state flash:quality_flash',
    water_conductivity_critical => 'cp cv viscosity drho_dp drho_dp_ref',
    melting_range               => 'lo hi',
    critical_point_values       => 't rho p iterations:uint32',
    scalar                      => 'value',
    measured_out                => 'value std_dev note:sint32',
    detail                      =>
        'code:sint32 set:uint32 expected:uint64 found:uint64 index:uint64 expected_value:double found_value:double field:string(32) reason:string(128)',
);

sub layout {
    my ( $kind, $prefix ) = @_;
    $prefix //= q{};
    my @fields;
    for my $item ( split /\s+/xms, $layouts{$kind} ) {
        my ( $name, $type ) = split /:/xms, $item;
        if ( defined $type && exists $layouts{$type} ) {
            push @fields, layout( $type, "$prefix$name" . q{_} );
        }
        else { push @fields, [ $prefix . $name, $type // 'real' ]; }
    }
    return @fields;
}

sub init {
    return if $ffi;
    require Math::RiceMath::Helmholtz;
    my $path = Math::RiceMath::Helmholtz::library_path();
    require FFI::Platypus;
    require FFI::Platypus::Record;
    require FFI::Platypus::Buffer;
    my $loader = FFI::Platypus->new( api => 2 );
    $loader->lib($path);

    for my $precision (qw(double float)) {
        for my $kind ( sort keys %layouts ) {
            my $class = __PACKAGE__ . q{::} . $kind . q{_} . $precision;
            my @fields;
            for my $field ( layout($kind) ) {
                my ( $name, $type ) = @{$field};
                $type = $precision if $type eq 'real';
                if ( $type =~ /\[\]\z/xms ) {
                    push @fields, "'opaque','$name','size_t','${name}_len'";
                }
                else { push @fields, "'$type','$name'"; }
            }

            # The package and layout contain only the fixed ABI table above.
            ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Record layouts require the generated package as caller.
            my $built = eval "package $class; FFI::Platypus::Record::record_layout_1(\$loader,"
                . join( q{,}, @fields ) . '); 1;';
            croak $@ if !$built;
            $classes{"$kind/$precision"} = $class;
        }
    }
    $ffi = $loader;
    return;
}

sub buffer_pointer {
    my ($bytes)   = @_;
    my ($address) = FFI::Platypus::Buffer::scalar_to_buffer( ${$bytes} );
    return $address;
}
sub pointer { my ($item) = @_; return buffer_pointer($item); }

sub make_record {
    my ( $kind, $precision, $data, $keep ) = @_;
    my $item = $classes{"$kind/$precision"}->new;
    for my $field ( layout($kind) ) {
        my ( $name, $type ) = @{$field};
        my $value = $data;

        # Fluid and component records embed inputs; term names may contain underscores.
        my @path = ( $kind eq 'fluid' || $kind eq 'component' )
            && $name =~ /\A(critical|ideal|residual)_(.*)\z/xms ? ( $1, $2 ) : ($name);
        $value = $value->{$_} for @path;
        if ( $type =~ /\A(.*)\[\]\z/xms ) {
            my $array_kind = $1;
            my $bytes      = join q{},
                map { ${ make_record( $array_kind, $precision, $_, $keep ) } } @{$value};
            $bytes = "\0" if !length $bytes;
            push @{$keep}, \$bytes;
            $item->$name( buffer_pointer( \$bytes ) );
            my $len = $name . '_len';
            $item->$len( scalar @{$value} );
        }
        else { $item->$name($value); }
    }
    push @{$keep}, $item;
    return $item;
}

# Retain each record and its nested slices until the native call returns.
sub record_array {
    my ( $kind, $data, $keep ) = @_;
    my $bytes = join q{}, map { ${ make_record( $kind, 'double', $_, $keep ) } } @{$data};
    $bytes = "\0" if !length $bytes;
    push @{$keep}, \$bytes;
    return buffer_pointer( \$bytes );
}

sub mixture_call {
    my ( $name, $x, @args ) = @_;
    init();
    my $n = @{$x};
    my ( @types, @values, @keep );
    my $fractions = pack 'd*', @{$x};
    $fractions = "\0" if !length $fractions;
    push @types,  'opaque';
    push @values, buffer_pointer( \$fractions );
    my %arity = (
        reducing_gerg           => 2,
        reducing_lj             => 2,
        mixture_alpha           => 4,
        departure               => 3,
        mixture_alpha_departure => 5
    );
    croak "$name expects $arity{$name} arguments after x" if @args != $arity{$name};
    my $reducing    = $name =~ /\Areducing_/xms;
    my $mixture     = $name =~ /\Amixture_/xms;
    my %result_kind = (
        reducing_gerg           => 'reducing',
        reducing_lj             => 'reducing',
        mixture_alpha           => 'mixture_values',
        mixture_alpha_departure => 'mixture_values',
        departure               => 'derivs'
    );
    my $kind = $result_kind{$name};

    if ( $reducing || $mixture ) {
        my $data = shift @args;
        check_component_count( $data, $n, $reducing ? 'pure' : 'components' );
        push @types,  'opaque';
        push @values, record_array( $reducing ? 'pure_critical' : 'component', $data, \@keep );
    }
    push @types,  'size_t';
    push @values, $n;
    if ( $reducing || !$mixture ) {
        my $pairs = shift @args;
        my $pair_kind
            = $reducing ? ( $name eq 'reducing_gerg' ? 'gerg_pair' : 'lj_pair' ) : 'departure_pair';
        push @types,  'opaque',                                   'size_t';
        push @values, record_array( $pair_kind, $pairs, \@keep ), scalar @{$pairs};
    }
    if ($mixture) {
        my $r = shift @args;
        push @types,  'opaque';
        push @values, pointer( make_record( 'reducing', 'double', $r, \@keep ) );
    }
    if ( !$reducing ) {
        push @types,  'double',    'double';
        push @values, shift @args, shift @args;
    }
    my @slopes = map { pack 'd*', (0) x ( $n || 1 ) } 1 .. ( $name eq 'departure' ? 1 : 2 );
    for my $slope (@slopes) {
        push @types,  'opaque';
        push @values, buffer_pointer( \$slope );
    }
    my $out    = $classes{"$kind/double"}->new;
    my $detail = $classes{'detail/double'}->new;
    push @types,  'opaque';
    push @values, pointer($out);
    if ( $name eq 'mixture_alpha_departure' ) {
        my $pairs = shift @args;
        push @types,  'opaque',                                         'size_t';
        push @values, record_array( 'departure_pair', $pairs, \@keep ), scalar @{$pairs};
    }
    croak "$name has extra arguments" if @args;
    my $cname    = 'rm_helmholtz_' . $name;
    my $function = $functions{$cname} //= $ffi->function( $cname, [ @types, 'opaque' ], 'sint32' );
    my $status   = $function->call( @values, pointer($detail) );
    throw_status( $status, $detail ) if $status;
    return mixture_result( $out, $kind, $n, \@slopes );
}

sub check_component_count {
    my ( $data, $n, $field ) = @_;
    return if @{$data} == $n;
    Math::RiceMath::Helmholtz::Error::InvalidInput->throw(
        kind_name => 'invalid_input',
        field     => $field,
        reason    => 'needs one entry per component'
    );
    return;
}

sub mixture_result {
    my ( $out, $kind, $n, $slopes ) = @_;
    my $mixture = $kind eq 'mixture_values';
    my %result;
    for my $field ( layout($kind) ) {
        my $key = $field->[0];
        if ($mixture) {
            my ( $part, $member ) = split /_/xms, $key, 2;
            $result{$part}{$member} = $out->$key;
        }
        else { $result{$key} = $out->$key; }
    }
    my @keys
        = $kind eq 'reducing' ? qw(dt_dx drho_dx) : $mixture ? qw(ideal_dx residual_dx) : ('dx');
    for my $i ( 0 .. $#keys ) {
        $result{ $keys[$i] } = [ ( unpack 'd*', $slopes->[$i] )[ 0 .. $n - 1 ] ];
    }
    return \%result;
}

sub c_text { my ($text) = @_; $text =~ s/\0.*\z//xms; return $text; }

sub throw_status {
    my ( $status, $detail ) = @_;
    my $kind  = $status % 256;
    my @names = qw(Success InvalidInput NoValue NoConvergence NullPointer Panic UnknownError
        InvalidInput InvalidInput NoValue);
    my @kinds = qw(success invalid_input no_value no_convergence null_pointer panic unknown_error
        bad_std_dev bad_correlation unavailable);
    my %error = (
        status    => $status,
        kind      => $kind,
        kind_name => $kinds[$kind],
        field     => c_text( $detail->field ),
        reason    => c_text( $detail->reason ),
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef
    );
    $error{field} = 'std_dev' if $kind == 7 && !length $error{field};
    my $bit = 1;

    for my $field (qw(expected found index expected_value found_value)) {
        $error{$field} = $detail->$field if $detail->set & $bit;
        $bit *= 2;
    }
    ( 'Math::RiceMath::Helmholtz::Error::' . $names[$kind] )->throw(%error);
    return;
}

# A measured input is a plain number or a { value => ..., std_dev => ... } record.
sub measured_pair {
    my ( $label, $arg ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    if ( blessed $arg || reftype $arg ne 'HASH' ) {
        Math::RiceMath::Helmholtz::Error::InvalidInput->throw(
            kind_name => 'invalid_input',
            field     => $label,
            reason    => 'an Uncertain object would lose its correlations; '
                . 'pass { value => ..., std_dev => ... } records',
            message => "correlation_lost ($label): a RiceMath Uncertain object would lose its "
                . 'correlations; pass { value => ..., std_dev => ... } records'
        );
    }
    my @keys = sort keys %{$arg};
    croak "input $label takes a record with the keys value and std_dev"
        if "@keys" ne 'std_dev value';
    my ( $value, $std_dev ) = @{$arg}{qw(value std_dev)};
    croak "input $label needs a number in value" if !looks_like_number($value);
    if ( !looks_like_number($std_dev) || !( $std_dev >= 0 && $std_dev <= 1.7976931348623157e308 ) )
    {
        Math::RiceMath::Helmholtz::Error::InvalidInput->throw(
            kind_name => 'bad_std_dev',
            field     => 'std_dev',
            reason    => "std_dev of input $label is negative, infinite or NaN",
            message => "bad_std_dev (std_dev): std_dev of input $label is negative, infinite or NaN"
        );
    }
    return ( $value, $std_dev );
}

sub measured_call {
    my ( $row,  $precision, @args ) = @_;
    my ( $name, undef,      @spec ) = @{$row};
    croak "$name expects " . scalar(@spec) . ' arguments' if @args != @spec;
    croak "$name takes no measured input" if $spec[-1] ne 't:real' || $spec[0] !~ /\Aterms:/xms;
    my ( @types, @values, @keep, $t );
    for my $spec (@spec) {
        my ( $label, $type ) = split /:/xms, $spec;
        my $arg = shift @args;
        if ( $type eq 'ancillary[]' ) {
            my $bytes = join q{},
                map { ${ make_record( 'ancillary', $precision, $_, \@keep ) } } @{$arg};
            $bytes = "\0" if !length $bytes;
            push @keep,   \$bytes;
            push @types,  'opaque',                  'size_t';
            push @values, buffer_pointer( \$bytes ), scalar @{$arg};
            next;
        }
        my @pair = measured_pair( $label, $arg );
        if ( $label eq 't' ) { $t = \@pair; next; }
        croak "input $label takes no deviation here; only t does" if $pair[1] > 0;
        push @types,  $precision;
        push @values, $pair[0];
    }
    return propagate( $name, $precision, \@types, \@values, $t );
}

sub propagate {
    my ( $name, $precision, $types, $values, $t ) = @_;
    my $format = $precision eq 'float' ? 'f' : 'd';
    my $size   = length pack $format, 0;
    my ( $value, $std_dev, $grad )
        = ( pack( $format, $t->[0] ), pack( $format, $t->[1] ), "\0" x $size );
    my $out    = $classes{"measured_out/$precision"}->new;
    my $detail = $classes{"detail/$precision"}->new;
    my $cname  = 'rm_helmholtz_' . $name . '_propagate' . ( $precision eq 'float' ? '_f32' : q{} );
    my $function = $functions{$cname}
        //= $ffi->function( $cname, [ @{$types}, ('opaque') x 6 ], 'sint32' );
    my $status = $function->call(
        @{$values},
        buffer_pointer( \$value ),
        buffer_pointer( \$std_dev ),
        undef, pointer($out), buffer_pointer( \$grad ),
        pointer($detail)
    );
    throw_status( $status, $detail ) if $status;
    return measured_result( $out, unpack $format, $grad );
}

sub measured_result {
    my ( $out, $gradient ) = @_;
    my $kind = $out->note % 256;
    if ( $kind == 2 ) {
        Math::RiceMath::Helmholtz::Error::NoValue->throw(
            kind_name => 'unavailable',
            field     => 't',
            reason    => 'a jump of the formula leaves no value for this output',
            message   => 'unavailable (t): a jump of the formula leaves no value for this output'
        );
    }
    carp
        'near_limit: t, the value plus or minus 2 standard deviations leaves the range of the input'
        if $kind == 1;
    return {
        value       => $out->value,
        std_dev     => $out->std_dev,
        gradient    => [$gradient],
        unavailable => {}
    };
}

sub call {
    my ( $row, $precision, @args ) = @_;
    my @original = @args;
    init();
    my ( $name, $result_kind, @spec ) = @{$row};
    croak "$name expects " . scalar(@spec) . ' arguments' if @args != @spec;
    my ( @types, @values, @keep );
    for my $spec (@spec) {
        my ( $arg, $type ) = split /:/xms, $spec;
        my $value = shift @args;
        if ( exists $layouts{$type} ) {
            push @types,  'opaque';
            push @values, pointer( make_record( $type, $precision, $value, \@keep ) );
        }
        elsif ( $type =~ /\A(.*)\[\]\z/xms ) {
            my $kind  = $1;
            my $bytes = join q{},
                map { ${ make_record( $kind, $precision, $_, \@keep ) } } @{$value};
            $bytes = "\0" if !length $bytes;
            push @keep,   \$bytes;
            push @types,  'opaque',                  'size_t';
            push @values, buffer_pointer( \$bytes ), scalar @{$value};
        }
        else {
            return measured_call( $row, $precision, @original ) if ref $value;
            push @types,  $type eq 'real' ? $precision : $type;
            push @values, $value;
        }
    }
    my $out      = $classes{"$result_kind/$precision"}->new;
    my $detail   = $classes{"detail/$precision"}->new;
    my $cname    = 'rm_helmholtz_' . $name . ( $precision eq 'float' ? '_f32' : q{} );
    my $function = $functions{$cname}
        //= $ffi->function( $cname, [ @types, 'opaque', 'opaque' ], 'sint32' );
    my $status = $function->call( @values, pointer($out), pointer($detail) );
    throw_status( $status, $detail ) if $status;
    return $out->value               if $result_kind eq 'scalar';
    my %result;
    for my $field ( layout($result_kind) ) { my $key = $field->[0]; $result{$key} = $out->$key; }
    return \%result;
}
1;
__END__
=head1 NAME

Math::RiceMath::Helmholtz::FFI - Internal ABI records and loader

=head1 DESCRIPTION

Loads lazily through the main module's native library search. Records follow the C header in native layout.
Input storage and error details belong to each invocation.

=cut
