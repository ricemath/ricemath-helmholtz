<?php

declare(strict_types=1);

// The loader order is the variable, php/lib/, then the system search; the error names each place.
require __DIR__ . '/support.php';

use RiceMath\Helmholtz\ErrorKind;
use RiceMath\Helmholtz\Library;
use RiceMath\Helmholtz\HelmholtzException;

$list = Library::candidates('/tmp/no-such-dir/x.so');
check($list[0] === '/tmp/no-such-dir/x.so', 'the variable is first');
check(str_ends_with($list[1], '/lib/' . Library::fileName()), 'php/lib/ is second');
check($list[2] === Library::fileName(), 'the system search is last');
check(count(Library::candidates(null)) === 2, 'no variable gives two places');
try {
    Library::open('/tmp/no-such-dir/x.so');
    check(false, 'a missing library was found');
} catch (HelmholtzException $e) {
    check($e->kind === ErrorKind::LibraryNotFound, 'kind of the loader error');
    check(str_contains($e->getMessage(), '/tmp/no-such-dir/x.so') && str_contains($e->getMessage(), 'lib/'), 'places in the text');
}
$real = getenv('RICEMATH_HELMHOLTZ_LIB');
check($real !== false && is_file($real), 'RICEMATH_HELMHOLTZ_LIB names the built library');
check(Library::open($real) instanceof FFI, 'the library opens from the variable');
echo "loader: passed\n";
