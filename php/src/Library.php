<?php

declare(strict_types=1);

namespace RiceMath\Helmholtz;

/** Loads the C library one time and gives the FFI object. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::open(getenv('RICEMATH_HELMHOLTZ_LIB') ?: null);
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_helmholtz_capi.dylib',
            'Windows' => 'ricemath_helmholtz_capi.dll',
            default => 'libricemath_helmholtz_capi.so',
        };
    }

    /**
     * Return the places to try: the variable, then php/lib/, then the system search.
     *
     * @return list<string>
     */
    public static function candidates(?string $env): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Open the library. The exception names each place that was tried. */
    public static function open(?string $env): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates($env) as $place) {
            try {
                return \FFI::cdef($declarations, $place);
            } catch (\FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        throw new HelmholtzException(
            ErrorKind::LibraryNotFound,
            'RICEMATH_HELMHOLTZ_LIB',
            'the C library was not found; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_HELMHOLTZ_LIB to the full path of ' . self::fileName(),
        );
    }
}
