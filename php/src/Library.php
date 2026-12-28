<?php

declare(strict_types=1);

namespace RiceMath\Unitary;

use FFI;

/** Loads the C library once and checks the status of each call. */
final class Library
{
    private static ?FFI $ffi = null;

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_unitary_capi.dll',
            'Darwin' => 'libricemath_unitary_capi.dylib',
            default => 'libricemath_unitary_capi.so',
        };
    }

    /**
     * Return the places to try, in order: the environment value, the folder lib/, the system.
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libDir): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libDir, '/\\') . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Load the library from the first place that works. */
    public static function load(?string $env = null, ?string $libDir = null): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new UnitaryException(ErrorKind::Load, -1, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $env ??= getenv('RICEMATH_UNITARY_LIB') ?: null;
        $libDir ??= dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib';
        $declarations = (string) file_get_contents(__DIR__ . DIRECTORY_SEPARATOR . 'declarations.h');
        $tried = [];
        foreach (self::candidates($env, $libDir) as $place) {
            if (str_contains($place, DIRECTORY_SEPARATOR) && !is_file($place)) {
                $tried[] = $place . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $place);
            } catch (\Throwable $e) {
                $tried[] = $place . ' (' . $e->getMessage() . ')';
            }
        }
        throw new UnitaryException(
            ErrorKind::Load,
            -1,
            'RICEMATH_UNITARY_LIB',
            'the C library was not found. Tried: ' . implode('; ', $tried)
        );
    }

    /** Return the loaded library. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Throw the exception of a failed call. */
    public static function check(FFI $ffi, int $status, \FFI\CData $detail): void
    {
        if ($status !== 0) {
            throw UnitaryException::fromC($ffi, $status, $detail);
        }
    }
}
