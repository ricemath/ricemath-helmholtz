<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. A failed check ends the program with exit code 1.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "\nROW " . substr((string) ($GLOBALS["lastline"] ?? ""), 0, 150) . "\n"); fwrite(STDERR, "FAIL: PHP message: $text ($file:$line)\n");
    exit(1);
});
require_once dirname(__DIR__) . '/src/autoload.php';

/** Stop the program with exit code 1 when a condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n" . ($GLOBALS["lastline"] ?? ""));
        exit(1);
    }
}

/** Return the root of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/** Return the names of the C functions in the headers; fail when there are none. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_helmholtz.h', 'ricemath_helmholtz_uncertain.h'] as $file) {
        $text = (string) file_get_contents(repo_root() . '/capi/include/' . $file);
        $text = preg_replace('~/\*.*?\*/~s', '', $text) ?? '';
        preg_match_all('/^(?:int32_t|const char \*)\s*(rm_helmholtz_\w+)\(/m', $text, $found);
        $names = array_merge($names, $found[1]);
    }
    check($names !== [], 'no function name was read from the C headers');
    return array_values(array_unique($names));
}
