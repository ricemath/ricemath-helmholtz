<?php

declare(strict_types=1);

// Run the examples of php/README.md and compare their output with the page.
// Usage: page.php <work folder for the example files>
require __DIR__ . '/support.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(preg_match_all('/```php\n(.*?)```\n\n```text\n(.*?)```/s', $page, $found, PREG_SET_ORDER) >= 1, 'no example with output on the page');
$work = $argv[1] ?? sys_get_temp_dir();
if (!is_dir($work)) {
    mkdir($work, 0777, true);
}
foreach ($found as $i => $pair) {
    $file = "$work/page-example-$i.php";
    file_put_contents($file, $pair[1]);
    $output = shell_exec('RICEMATH_HELMHOLTZ_AUTOLOAD=' . escapeshellarg(dirname(__DIR__) . '/src/autoload.php')
        . ' ' . escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1');
    check($output === $pair[2], "output of page example $i differs. Got:\n$output\nPage:\n{$pair[2]}");
}
// Each function has a place in the table of the page.
$table = (string) preg_replace('/^.*php-functions:begin[^\n]*\n(.*)<!-- php-functions:end -->.*$/s', '$1', $page);
check($table !== $page, 'the function table markers are missing');
foreach (RiceMath\Helmholtz\Meta::FUNCTIONS as $name => $_) {
    $method = lcfirst(str_replace('_', '', ucwords(preg_replace(['/_f32_u$/'], ['_u_f32'], substr($name, 13)) ?? '', '_')));
    check(str_contains($table, "`$method`"), "the table has no line for $method");
}
echo 'page: ' . count($found) . " examples ran and match the page; every function has a table line\n";
