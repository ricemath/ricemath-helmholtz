<?php

declare(strict_types=1);

namespace RiceMath\Helmholtz;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
    case LibraryNotFound = 100;

    /** Return the kind of a C code; an unknown number gives UnknownError. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
