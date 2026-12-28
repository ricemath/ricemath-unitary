<?php

declare(strict_types=1);

namespace RiceMath\Unitary;

use FFI;
use FFI\CData;

/** The kind of an error. The numbers 1 to 5 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    /** The C library could not be loaded. */
    case Load = 100;
}

/** The one exception of the package. It has the fields of the C error detail. */
final class UnitaryException extends \RuntimeException
{
    private const SET_EXPECTED = 1;
    private const SET_FOUND = 2;
    private const SET_INDEX = 4;
    private const SET_EXPECTED_VALUE = 8;
    private const SET_FOUND_VALUE = 16;

    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $argumentIndex,
        public readonly string $field,
        public readonly string $reason,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }

    /** Make the exception for a status and a detail of the C library. */
    public static function fromC(FFI $ffi, int $status, CData $detail): self
    {
        $kind = ErrorKind::tryFrom($ffi->rm_unitary_error_kind($status)) ?? ErrorKind::UnknownError;
        $set = $detail->set;
        return new self(
            $kind,
            $status > 255 ? ($status >> 8) - 1 : -1,
            FFI::string($detail->field),
            FFI::string($detail->reason),
            ($set & self::SET_EXPECTED) !== 0 ? $detail->expected : null,
            ($set & self::SET_FOUND) !== 0 ? $detail->found : null,
            ($set & self::SET_INDEX) !== 0 ? $detail->index : null,
            ($set & self::SET_EXPECTED_VALUE) !== 0 ? $detail->expected_value : null,
            ($set & self::SET_FOUND_VALUE) !== 0 ? $detail->found_value : null,
        );
    }

    /** Make the exception for an input that the package refuses before the call. */
    public static function local(string $field, string $reason, int $index = -1): self
    {
        return new self(ErrorKind::InvalidInput, $index, $field, $reason);
    }
}
