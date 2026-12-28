<?php

declare(strict_types=1);

// Each C function needs a call in the wrapper or a line in php/not-in-this-package.tsv.
require __DIR__ . '/support.php';

/**
 * Return the functions that have no wrapper call and no reason line.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function uncovered(array $names, string $source, array $reasons): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = str_contains($source, "Call::run('$name'")
            || str_contains($source, "->{$name}(");
        if (!$called && !isset($reasons[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = header_functions();
$source = (string) file_get_contents(dirname(__DIR__) . '/src/Helmholtz.php');
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    if (count($parts) === 2 && $parts[0] !== '' && !str_starts_with($line, '#')) {
        check(trim($parts[1]) !== '', "the line for {$parts[0]} has no reason");
        $reasons[$parts[0]] = $parts[1];
    }
}
$missing = uncovered($names, $source, $reasons);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
// A function that has neither must be found and named (the rule itself is tested).
$probe = uncovered(array_merge($names, ['rm_helmholtz_probe_bulk', 'rm_helmholtz_probe_batch']), $source, $reasons);
check($probe === ['rm_helmholtz_probe_bulk', 'rm_helmholtz_probe_batch'], 'the coverage rule does not name a missing function');
$meta = RiceMath\Helmholtz\Meta::FUNCTIONS;
foreach ($names as $name) {
    check(isset($meta[$name]) || isset($reasons[$name]) || str_contains($source, "->{$name}("), "no parameter table for $name");
}
echo 'coverage: ' . count($names) . " C functions read from the headers, each has a PHP call or a reason\n";
