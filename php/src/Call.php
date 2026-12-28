<?php

declare(strict_types=1);

namespace RiceMath\Helmholtz;

/** Moves PHP values into C memory, calls a C function and reads the result. */
final class Call
{
    /** Parameter kinds that are inputs. */
    private const REAL_ARRAY = ['reals', 'nullable'];

    /**
     * Call a C function with the visible arguments.
     *
     * @param array<int, mixed> $args
     */
    public static function run(string $name, array $args): mixed
    {
        $ffi = Library::ffi();
        $rows = Meta::FUNCTIONS[$name];
        $detail = $ffi->new('rm_helmholtz_error_detail');
        $keep = [];
        $counts = [];
        $cargs = [];
        $outs = [];
        $next = 0;
        foreach ($rows as [$kind, $pname, $ctype]) {
            switch ($kind) {
                case 'detail':
                    $cargs[] = \FFI::addr($detail);
                    break;
                case 'len':
                    $cargs[] = self::length($ctype, $counts, $pname);
                    break;
                case 'outr':
                case 'outs':
                case 'outm':
                case 'xout':
                case 'grad':
                    $outs[$pname] = self::output($ffi, $kind, $ctype, $counts);
                    $cargs[] = $outs[$pname][1];
                    break;
                default:
                    $cargs[] = self::input($ffi, $kind, $args[$next++], $ctype, $keep);
                    if ($kind === 'structs' || in_array($kind, self::REAL_ARRAY, true)) {
                        $counts[$pname] = count(end($keep) ?: []);
                    }
            }
        }
        $code = $ffi->$name(...$cargs);
        if ($code !== 0) {
            throw HelmholtzException::fromDetail($code, $detail);
        }
        return self::result($outs);
    }

    /**
     * Return the C length of arrays; arrays with one shared length must agree.
     *
     * @param array<string, int> $counts
     */
    private static function length(string $governed, array $counts, string $field): int
    {
        $seen = [];
        foreach (explode(',', $governed) as $array) {
            $seen[$array] = $counts[$array] ?? 0;
        }
        if (count(array_unique($seen)) > 1) {
            throw new HelmholtzException(
                ErrorKind::InvalidInput,
                $field,
                'the arrays ' . implode(', ', array_keys($seen)) . ' must have the same length',
            );
        }
        return (int) (reset($seen) ?: 0);
    }

    /**
     * Make the C value of one input.
     *
     * @param array<int, mixed> $keep
     */
    private static function input(\FFI $ffi, string $kind, mixed $value, string $ctype, array &$keep): mixed
    {
        switch ($kind) {
            case 'real':
            case 'int':
                $keep[] = null;
                return $value;
            case 'measured':
                $keep[] = null;
                $m = $ffi->new($ctype);
                $m->value = $value->value;
                $m->std_dev = $value->stdDev;
                return $m;
            case 'struct':
                $type = $ffi->type($ctype);
                $s = $ffi->new($type);
                self::fill($ffi, $s, $type, $value, $keep);
                $keep[] = null;
                $keep[] = $s;
                return \FFI::addr($s);
            case 'nullable':
                if ($value === null) {
                    $keep[] = [];
                    return null;
                }
                // Fall through: a table is a list of reals.
            default:
                $keep[] = $value;
                return $kind === 'structs'
                    ? self::structArray($ffi, $value, $ctype, $keep)
                    : self::realArray($ffi, $value, $ctype, $keep);
        }
    }

    /**
     * Make a C array of reals.
     *
     * @param list<float> $values
     * @param array<int, mixed> $keep
     */
    private static function realArray(\FFI $ffi, array $values, string $ctype, array &$keep): mixed
    {
        if ($values === []) {
            return null;
        }
        $array = $ffi->new($ctype . '[' . count($values) . ']');
        foreach (array_values($values) as $i => $v) {
            $array[$i] = $v;
        }
        $keep[] = $array;
        return $array;
    }

    /**
     * Make a C array of structures.
     *
     * @param list<array<string, mixed>> $items
     * @param array<int, mixed> $keep
     */
    private static function structArray(\FFI $ffi, array $items, string $ctype, array &$keep): mixed
    {
        if ($items === []) {
            return null;
        }
        $type = $ffi->type($ctype);
        $array = $ffi->new(\FFI::arrayType($type, [count($items)]));
        foreach (array_values($items) as $i => $item) {
            self::fill($ffi, $array[$i], $type, $item, $keep);
        }
        $keep[] = $array;
        return $array;
    }

    /**
     * Fill a C structure from a PHP array; a pointer field with a _len field is a list.
     *
     * @param array<string, mixed> $data
     * @param array<int, mixed> $keep
     */
    private static function fill(\FFI $ffi, \FFI\CData $dest, \FFI\CType $type, array $data, array &$keep): void
    {
        foreach ($type->getStructFieldNames() as $field) {
            $ftype = $type->getStructFieldType($field);
            $kind = $ftype->getKind();
            if (str_ends_with($field, '_len')) {
                continue;
            }
            if ($kind === \FFI\CType::TYPE_POINTER) {
                $items = $data[$field] ?? [];
                $ptr = self::structArray($ffi, $items, self::pointeeName($ftype), $keep);
                $dest->$field = $ptr === null ? null : $ffi->cast($ftype, $ptr);
                $dest->{$field . '_len'} = count($items);
            } elseif ($kind === \FFI\CType::TYPE_STRUCT) {
                self::fill($ffi, $dest->$field, $ftype, $data[$field] ?? [], $keep);
            } else {
                if (!array_key_exists($field, $data)) {
                    throw new HelmholtzException(ErrorKind::InvalidInput, $field, 'missing field');
                }
                $dest->$field = $data[$field];
            }
        }
    }

    /** Return the type name that a pointer type points to. */
    private static function pointeeName(\FFI\CType $pointer): string
    {
        return preg_replace('/^(struct )?/', '', $pointer->getPointerType()->getName()) ?? '';
    }

    /**
     * Make the C memory of one output.
     *
     * @param array<string, int> $counts
     * @return array{0: string, 1: mixed, 2: string}
     */
    private static function output(\FFI $ffi, string $kind, string $ctype, array $counts): array
    {
        $n = $counts['value'] ?? (count($counts) > 0 ? (int) reset($counts) : 0);
        switch ($kind) {
            case 'outr':
                $cell = $ffi->new($ctype . '[1]');
                return [$kind, $cell, $ctype];
            case 'outs':
            case 'outm':
                $cell = $ffi->new($ctype);
                return [$kind, \FFI::addr($cell), $ctype, $cell];
            default:
                $elem = str_contains($ctype, 'float') ? 'float' : 'double';
                return [$kind, $ffi->new($elem . '[' . max($n, 1) . ']'), $n];
        }
    }

    /**
     * Read the outputs into PHP values.
     *
     * @param array<string, array<int, mixed>> $outs
     */
    private static function result(array $outs): mixed
    {
        $extra = [];
        $main = null;
        $grad = [];
        foreach ($outs as $name => $out) {
            switch ($out[0]) {
                case 'outr':
                    $main = (float) $out[1][0];
                    break;
                case 'outs':
                    $class = 'RiceMath\\Helmholtz\\' . self::className($out[2]);
                    $main = $class::fromC($out[3]);
                    break;
                case 'outm':
                    $main = $out[3];
                    break;
                case 'grad':
                    $grad = self::list($out[1], $out[2]);
                    break;
                default:
                    $extra[$name] = self::list($out[1], $out[2]);
            }
        }
        if ($main instanceof \FFI\CData) {
            $main = Uncertain::fromC($main, $grad);
        }
        return $extra === [] ? $main : ['value' => $main] + $extra;
    }

    /** Return the class name of a structure type. */
    private static function className(string $ctype): string
    {
        $base = preg_replace('/_f32$/', '', substr($ctype, strlen('rm_helmholtz_'))) ?? '';
        return str_replace(' ', '', ucwords(str_replace('_', ' ', $base)));
    }

    /**
     * Read a C array into a PHP list.
     *
     * @return list<float>
     */
    private static function list(\FFI\CData $array, int $n): array
    {
        $list = [];
        for ($i = 0; $i < $n; $i++) {
            $list[] = (float) $array[$i];
        }
        return $list;
    }
}
