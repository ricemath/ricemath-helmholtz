<?php

declare(strict_types=1);

namespace RiceMath\Helmholtz;

/** The only exception of the package; it holds the fields of the C error detail. */
final class HelmholtzException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $code_ = 0,
        public readonly int $position = -1,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ($field === '' ? '' : ' (' . $field . ')')
            . ($reason === '' ? '' : ': ' . $reason), $code_);
    }

    /** Build the exception from a C code and the C error detail. */
    public static function fromDetail(int $code, \FFI\CData $d): self
    {
        return new self(
            ErrorKind::fromCode($code),
            \FFI::string($d->field),
            \FFI::string($d->reason),
            $code,
            ($code >> 8) - 1,
            (int) $d->set,
            (int) $d->expected,
            (int) $d->found,
            (int) $d->index,
            (float) $d->expected_value,
            (float) $d->found_value,
        );
    }
}
