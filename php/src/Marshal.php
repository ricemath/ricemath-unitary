<?php

declare(strict_types=1);

namespace RiceMath\Unitary;

use FFI;
use FFI\CData;

/** Moves numbers between PHP values and C data. */
final class Marshal
{
    /** @param array<mixed> $values */
    private static function numbers(array $values, string $name, int $index): void
    {
        if (!array_is_list($values)) {
            throw UnitaryException::local($name, 'must be a list of numbers', $index);
        }
        foreach ($values as $v) {
            if (!is_int($v) && !is_float($v)) {
                throw UnitaryException::local($name, 'must hold only numbers', $index);
            }
        }
    }

    /**
     * Make a C array of numbers.
     *
     * @param array<mixed> $values
     */
    public static function vec(FFI $ffi, string $ctype, array $values, ?int $n, string $name, int $index): CData
    {
        self::numbers($values, $name, $index);
        if ($n !== null && count($values) !== $n) {
            throw UnitaryException::local($name, "must have $n numbers", $index);
        }
        $c = $ffi->new($ctype . '[' . max(1, count($values)) . ']');
        foreach ($values as $i => $v) {
            $c[$i] = (float) $v;
        }
        return $c;
    }

    /**
     * Make a C array of complex numbers from re, im pairs.
     *
     * @param array<mixed> $values
     * @return array{0: CData, 1: int}
     */
    public static function complexes(FFI $ffi, string $ctype, array $values, string $name, int $index): array
    {
        self::numbers($values, $name, $index);
        if (count($values) % 2 !== 0) {
            throw UnitaryException::local($name, 'must hold re, im pairs', $index);
        }
        $n = intdiv(count($values), 2);
        $c = $ffi->new($ctype . '[' . max(1, $n) . ']');
        for ($i = 0; $i < $n; $i++) {
            $c[$i]->re = (float) $values[2 * $i];
            $c[$i]->im = (float) $values[2 * $i + 1];
        }
        return [$c, $n];
    }

    /** Make a C matrix from a Matrix. */
    public static function mat(FFI $ffi, string $ctype, Matrix $m, int $dim, string $name, int $index): CData
    {
        if ($m->dim !== $dim) {
            throw UnitaryException::local($name, "must be a $dim by $dim matrix", $index);
        }
        $c = $ffi->new($ctype);
        for ($r = 0; $r < $dim; $r++) {
            for ($k = 0; $k < $dim; $k++) {
                $c->m[$r][$k]->re = (float) $m->re($r, $k);
                $c->m[$r][$k]->im = (float) $m->im($r, $k);
            }
        }
        return $c;
    }

    /**
     * Read a C array of numbers.
     *
     * @return list<float>
     */
    public static function floats(CData $c, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $c[$i];
        }
        return $out;
    }
}
