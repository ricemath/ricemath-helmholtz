<?php

declare(strict_types=1);

// Load the package without Composer.
foreach (['ErrorKind', 'HelmholtzException', 'Measured', 'Uncertain', 'Library', 'Call', 'Meta',
    'Results', 'Helmholtz'] as $file) {
    require_once __DIR__ . '/' . $file . '.php';
}
