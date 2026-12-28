<?php

declare(strict_types=1);

// The exception holds the kind and the fields of the C error detail.
require __DIR__ . '/support.php';

use RiceMath\Helmholtz\ErrorKind;
use RiceMath\Helmholtz\Helmholtz;
use RiceMath\Helmholtz\HelmholtzException;

$ideal = ['a1' => 0.0, 'a2' => 0.0, 'c' => 1.0, 'power' => [], 'planck' => []];
try {
    Helmholtz::alpha0($ideal, 0.0, 1.0);
    check(false, 'delta 0 was accepted');
} catch (HelmholtzException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of the delta error');
    check($e->field === 'delta' && $e->position === 1, 'field and position of the delta error');
    check($e->reason !== '' && str_contains($e->getMessage(), 'InvalidInput'), 'text of the delta error');
}
try {
    Helmholtz::sublimationPressure(10.0);
    check(false, 'low t was accepted');
} catch (HelmholtzException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of the sublimation error');
}
try {
    Helmholtz::sublimationPressurePropagate([230.0], [-1.0], null);
    check(false, 'a negative standard deviation was accepted');
} catch (HelmholtzException $e) {
    check($e->kind === ErrorKind::BadStdDev, 'kind of the standard deviation error');
}
try {
    Helmholtz::alpha0(['a1' => 0.0], 1.0, 1.0);
    check(false, 'a missing field was accepted');
} catch (HelmholtzException $e) {
    check($e->field !== '', 'a missing field is named');
}
check(Helmholtz::errorKindName(1) !== '' && Helmholtz::version() !== '', 'fixed interface');
check(ErrorKind::fromCode(999 * 256 + 77) === ErrorKind::UnknownError, 'unknown kind number');
$u = Helmholtz::sublimationPressureU(new RiceMath\Helmholtz\Measured(230.0, 0.5));
check($u->stdDev > 0 && $u->note === 0 && abs($u->value - Helmholtz::sublimationPressure(230.0)) === 0.0, 'value with std dev');
echo "errors: passed\n";
