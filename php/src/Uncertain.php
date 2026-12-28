<?php

declare(strict_types=1);

namespace RiceMath\Helmholtz;

/**
 * A result with a standard deviation and a note (0 is nothing to report).
 * The gradient has one entry for each measured input, or none.
 */
final readonly class Uncertain
{
    /** @param list<float> $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient = [],
    ) {
    }

    /** Build the result from a C measured_out record. */
    public static function fromC(\FFI\CData $c, array $gradient = []): self
    {
        return new self((float) $c->value, (float) $c->std_dev, (int) $c->note, $gradient);
    }
}
