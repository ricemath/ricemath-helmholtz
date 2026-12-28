<?php

declare(strict_types=1);

// Replay the data that the Java tests replay: the fixture stream (equal bits) and the
// uncertain reference table (value bits, standard deviation and gradient at 1e-9).
// Usage: replay.php <fixture stream> <uncertain reference table>
require __DIR__ . '/support.php';

use RiceMath\Helmholtz\Helmholtz;
use RiceMath\Helmholtz\HelmholtzException;
use RiceMath\Helmholtz\Library;
use RiceMath\Helmholtz\Measured;
use RiceMath\Helmholtz\Meta;

const NAMES = ['alpha0', 'alphar', 'powerTerms', 'gaussTerms', 'nonanalyticTerms',
    'ancillaryPressure', 'ancillaryLiquidDensity', 'ancillaryVaporDensity', 'state', 'densityPt',
    'flashPt', 'saturationT', 'saturationP', 'virialB', 'virialC', 'boyleTemperature',
    'surfaceTension', 'surfaceTensionDt', 'ancillaryPressureDt', 'ancillaryLiquidDensityDt',
    'ancillaryVaporDensityDt', 'sinhCoshTerms', 'doubleExpTerms', 'spinodalDensities',
    'ancillaryTemperature', 'saturationPFromAncillary', 'stateDerived', 'vaporization',
    'saturationSlopes', 'flashPh', 'flashPs', 'flashTq', 'flashPq', 'flashTrho', 'virialBDt',
    'jouleThomsonZeroDensity', 'jouleThomsonInversionZeroDensity'];

/** Reads the bits of doubles of one row, in order. */
final class Cursor
{
    /** @var list<float> */
    public array $values = [];
    public int $index = 0;

    public function __construct(string $text)
    {
        if ($text !== '-') {
            foreach (explode(',', $text) as $hex) {
                $this->values[] = unpack('E', (string) hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
            }
        }
    }

    public function next(): float
    {
        return $this->values[$this->index++];
    }

    public function left(): int
    {
        return count($this->values) - $this->index;
    }
}

/** Read one model structure (fluid, ideal, residual, ...) by the C field order. */
function model(FFI $ffi, Cursor $c, string $ctype): array
{
    $type = $ffi->type($ctype);
    $fields = array_values(array_filter($type->getStructFieldNames(), static fn ($f) => !str_ends_with($f, '_len')));
    $first = null;
    foreach ($fields as $i => $f) {
        if ($type->getStructFieldType($f)->getKind() === FFI\CType::TYPE_POINTER) {
            $first = $i;
            break;
        }
    }
    $counts = [];
    $data = [];
    foreach ($fields as $i => $f) {
        if ($i === $first) {
            for ($j = $i; $j < count($fields); $j++) {
                $counts[$j] = (int) $c->next();
            }
        }
        $ft = $type->getStructFieldType($f);
        $kind = $ft->getKind();
        if ($kind === FFI\CType::TYPE_POINTER) {
            $data[$f] = terms($ffi, $c, pointee($ft), $counts[$i]);
        } elseif ($kind === FFI\CType::TYPE_STRUCT) {
            $data[$f] = model($ffi, $c, $ft->getName());
        } else {
            $data[$f] = scalar($kind, $c->next());
        }
    }
    return $data;
}

function pointee(FFI\CType $pointer): string
{
    return preg_replace('/^(struct )?/', '', $pointer->getPointerType()->getName()) ?? '';
}

function scalar(int $kind, float $v): float|int
{
    $ints = [FFI\CType::TYPE_UINT32, FFI\CType::TYPE_SINT32, FFI\CType::TYPE_UINT64, FFI\CType::TYPE_SINT64];
    return in_array($kind, $ints, true) ? (int) $v : $v;
}

/** Read a count of flat term records. */
function terms(FFI $ffi, Cursor $c, string $ctype, int $count): array
{
    $list = [];
    for ($i = 0; $i < $count; $i++) {
        $list[] = model($ffi, $c, $ctype);
    }
    return $list;
}

/** Build the PHP arguments of one row, as the Java replay does. */
function inputs(FFI $ffi, int $k, string $cname, Cursor $c): array
{
    $rows = array_values(array_filter(Meta::FUNCTIONS[$cname], static fn ($r) => in_array($r[0], ['real', 'int', 'struct', 'structs'], true)));
    $args = [];
    $scalar = static fn (array $r) => $r[0] === 'int' ? (int) $c->next() : $c->next();
    if ($k === 21) {
        $tau = $c->next();
        $args[0] = terms($ffi, $c, $rows[0][2], (int) $c->next());
        $args[1] = terms($ffi, $c, $rows[1][2], intdiv($c->left(), 2));
        $args[2] = $tau;
    } elseif ($rows[0][0] === 'structs') {
        for ($i = 1; $i < count($rows); $i++) {
            $args[$i] = $scalar($rows[$i]);
        }
        $width = count($ffi->type($rows[0][2])->getStructFieldNames());
        $args[0] = terms($ffi, $c, $rows[0][2], intdiv($c->left(), $width));
    } else {
        $args[0] = model($ffi, $c, $rows[0][2]);
        if ($k === 25) {
            $min = $c->next();
            $pressure = $c->next();
            $args[1] = terms($ffi, $c, $rows[1][2], (int) $c->next());
            $args[2] = terms($ffi, $c, $rows[2][2], (int) $c->next());
            $args[3] = terms($ffi, $c, $rows[3][2], intdiv($c->left(), 2));
            $args[4] = $min;
            $args[5] = $pressure;
        } else {
            for ($i = 1; $i < count($rows); $i++) {
                $args[$i] = $scalar($rows[$i]);
            }
        }
    }
    check($c->left() === 0, 'unconsumed fixture input');
    ksort($args);
    return $args;
}

/** Flatten a result into a list of numbers, in field order. */
function flatten(mixed $value, array &$out): void
{
    if (is_int($value) || is_float($value)) {
        $out[] = (float) $value;
        return;
    }
    foreach (get_object_vars($value) as $part) {
        flatten($part, $out);
    }
}

function same_bits(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('E', $a) === pack('E', $b);
}

/** Replay one stream row. */
function replay_row(FFI $ffi, string $line): void
{
    $row = explode("\t", $line);
    $k = (int) $row[2];
    $f32 = $row[1] === '24';
    $method = NAMES[$k] . ($f32 ? 'F32' : '');
    $cname = 'rm_helmholtz_' . strtolower((string) preg_replace('/([A-Z])/', '_$1', NAMES[$k])) . ($f32 ? '_f32' : '');
    $name = array_key_exists($cname, Meta::FUNCTIONS) ? $cname : null;
    check($name !== null, "no C function for $method ($cname)");
    $args = inputs($ffi, $k, $name, new Cursor($row[4]));
    $code = (int) $row[6];
    try {
        $result = Helmholtz::$method(...$args);
        check($code === 0, "expected a native rejection: $line");
        $actual = [];
        if ($k === 33) {
            $actual[] = (float) $result->phase;
            if ($result->phase !== 0) {
                flatten($result->quality, $actual);
            }
            flatten($result->phase === 0 ? $result->state : $result->flash, $actual);
        } else {
            flatten($result, $actual);
        }
        $expected = new Cursor($row[5]);
        check(count($actual) === count($expected->values), "result shape: $line");
        foreach ($actual as $v) {
            $want = $expected->next();
            check(same_bits($v, $want), $method . " got " . var_export($v, true) . ", expected " . var_export($want, true) . ": " . $row[3]);
        }
    } catch (HelmholtzException $e) {
        $field = $e->field === '' ? '-' : $e->field;
        check($code !== 0 && $e->kind->value === ($code & 255) && $field === $row[7], "wrong native error: $line ({$e->getMessage()})");
        check(str_contains($e->getMessage(), $e->kind->name), 'the text names the kind');
    }
}

function replay_stream(string $path): void
{
    $lines = file($path, FILE_IGNORE_NEW_LINES) ?: [];
    check($lines !== [], 'the fixture stream is empty');
    $ffi = Library::ffi();
    $count = 0;
    $seen = [[], []];
    foreach ($lines as $line) {
        if (str_starts_with($line, 'END ')) {
            check((int) substr($line, 4) === $count, 'END count');
            continue;
        }
        replay_row($ffi, $line);
        $r = explode("\t", $line);
        $seen[$r[1] === '24' ? 1 : 0][(int) $r[2]] = true;
        $count++;
    }
    check(end($lines) === "END $count", 'missing END');
    foreach ([0, 1] as $precision) {
        for ($k = 0; $k < count(NAMES); $k++) {
            check(isset($seen[$precision][$k]), 'no data for ' . NAMES[$k] . ($precision ? ' in float' : ' in double'));
        }
    }
    echo "PHP replay: $count fixture rows with equal bits (double and float)\n";
}

function close_to(float $a, float $b): bool
{
    return abs($a - $b) <= 1e-9 * abs($b);
}

function ice_code(string $name): int
{
    return match (substr($name, strlen('melting_pressure_'))) {
        'Ih' => 0, 'III' => 1, 'V' => 2, 'VI' => 3, default => 4,
    };
}

/** Replay the rows anc and wat of the uncertain reference table. */
function replay_reference(string $path): void
{
    $terms = [['n' => -4.0, 't' => 1.5], ['n' => 1.25, 't' => 2.5], ['n' => 0.75, 't' => 1.75]];
    $tc = 250.0;
    $xc = 2.0e6;
    $rows = 0;
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        $f = explode("\t", $line);
        if ($f[0] !== 'anc' && $f[0] !== 'wat') {
            continue;
        }
        [$t, $u, $grad, $sd] = [(float) $f[2], (float) $f[3], (float) $f[4], (float) $f[5]];
        $name = $f[1];
        $m = lcfirst(str_replace('_', '', ucwords($name, '_')));
        if (str_starts_with($name, 'melting_pressure_')) {
            $lead = [ice_code($name)];
            $m = 'meltingPressure';
        } elseif ($name === 'sublimation_pressure') {
            $lead = [];
        } elseif (str_starts_with($name, 'surface_tension')) {
            $lead = [$terms, $tc];
        } else {
            $lead = [$terms, $tc, $xc];
        }
        $plain = Helmholtz::$m(...$lead, ...[$t]);
        $measured = Helmholtz::{$m . 'U'}(...$lead, ...[new Measured($t, $u)]);
        $with = Helmholtz::{$m . 'Propagate'}(...$lead, ...[[$t], [$u], null]);
        check(same_bits($measured->value, $plain), "$line value bits");
        check(close_to($measured->stdDev, $sd), "$line stdDev {$measured->stdDev}");
        check(close_to($with->gradient[0], $grad), "$line gradient {$with->gradient[0]}");
        $rows++;
    }
    check($rows > 0, 'no reference rows replayed');
    $d = Helmholtz::sublimationPressure(250.0);
    $s = Helmholtz::sublimationPressureF32(250.0);
    check($d > 0 && $s > 0 && abs($s - $d) <= 1e-5 * $d, 'float close to double');
    echo "PHP replay: $rows reference rows (bits of the value, 1e-9 for std dev and gradient)\n";
}

check(count($argv) === 3, 'usage: replay.php <fixture stream> <uncertain reference table>');
replay_stream($argv[1]);
replay_reference($argv[2]);
$covered = [];
foreach (NAMES as $n) {
    $base = 'rm_helmholtz_' . strtolower((string) preg_replace('/([A-Z])/', '_$1', $n));
    $covered[$base] = $covered[$base . '_f32'] = true;
}
$none = array_values(array_filter(array_keys(Meta::FUNCTIONS), static fn ($f) => !isset($covered[$f])));
echo count($none) . " functions have no replay data in the fixture stream (reason: the Java tests replay none for them;"
    . " the uncertain, water, melting and mixture calls are covered by the reference table, the errors test"
    . " and the coverage test): " . implode(' ', array_map(static fn ($f) => substr($f, 13), $none)) . "\n";
