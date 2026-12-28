<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Unitary\ErrorKind;
use RiceMath\Unitary\Matrix;
use RiceMath\Unitary\Unitary;
use RiceMath\Unitary\UnitaryException;

/** @return list<float> */
function numbers(string $s): array
{
    if ($s === '-') {
        return [];
    }
    return array_map(static fn (string $x): float => match ($x) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $x,
    }, explode(';', $s));
}

/** Return the length of a slice argument, as the Java replay does. */
function slice_length(int $i, int $count, int $total, int $at, int $d): int
{
    if ($i === $count - 1) {
        return $total - $at;
    }
    $full = 2 * $d * $d;
    return $d >= 1 && $d <= 16 && $full <= $total ? $full : intdiv(intdiv($total, 2), 2) * 2;
}

/**
 * Build the call arguments from the numbers of a row.
 *
 * @param list<string> $kinds
 * @param list<float> $a
 * @param list<float> $ints
 * @return list<mixed>
 */
function arguments(array $kinds, array $a, array $ints): array
{
    $out = [];
    $at = 0;
    foreach ($kinds as $i => $kind) {
        if ($kind === 'int') {
            $out[] = (int) $ints[0];
        } elseif ($kind === 'float') {
            $out[] = $a[$at++];
        } else {
            $n = match (true) {
                $kind === 'mat2' => 8,
                $kind === 'mat4' => 32,
                str_starts_with($kind, 'vec:') => (int) substr($kind, 4),
                $kind === 'complexes' => slice_length($i, count($kinds), count($a), $at, (int) ($ints[0] ?? 0)),
                default => count($a) - $at,
            };
            $part = array_slice($a, $at, $n);
            $out[] = match ($kind) {
                'mat2' => new Matrix(2, $part),
                'mat4' => new Matrix(4, $part),
                default => $part,
            };
            $at += $n;
        }
    }
    check($at === count($a), 'argument count: ' . $at . ' vs ' . count($a));
    return $out;
}

/** @return list<float> */
function flat(mixed $v): array
{
    if (is_int($v) || is_float($v)) {
        return [(float) $v];
    }
    if (is_bool($v)) {
        return [$v ? 1.0 : 0.0];
    }
    if ($v instanceof Matrix) {
        return $v->data;
    }
    $out = [];
    $items = is_array($v) ? $v : get_object_vars($v);
    foreach ($items as $item) {
        if (is_array($item) && $item !== [] && is_object($item[0])) {
            continue;
        }
        $out = array_merge($out, flat($item));
    }
    return $out;
}

/** @param list<float> $raw @return list<float> */
function observe(string $name, array $raw): array
{
    return match ($name) {
        'symmetric_unitary_eigen' => array_slice($raw, 0, 4),
        'weyl_chamber' => array_slice($raw, 7, 3),
        'kak_decompose' => array_slice($raw, 17, 3),
        'kron_factor' => array_map(
            static fn (int $j): float => hypot($raw[$j], $raw[$j + 1]),
            [1, 3, 9, 11]
        ),
        default => $raw,
    };
}

/** Replay one value table, and return the row count and the names replayed. */
function replay(string $file, bool $f32): array
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $rows = 0;
    $seen = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $c = explode("\t", $line);
        $method = camel($c[0]) . ($f32 ? 'F32' : '');
        check(method_exists(Unitary::class, $method), "no PHP method for {$c[0]}");
        $seen[$c[0]] = true;
        $args = arguments(Unitary::SIGNATURES[$c[0]], numbers($c[4]), numbers($c[3]));
        $label = basename($file) . " {$c[0]} {$c[2]}";
        if ($c[5] !== '-') {
            try {
                [Unitary::class, $method](...$args);
                check(false, "$label: no exception");
            } catch (UnitaryException $e) {
                $want = explode(':', $c[5]);
                $kind = $want[0] === 'NoValue' ? ErrorKind::NoValue : ErrorKind::InvalidInput;
                check($e->kind === $kind, "$label: kind {$e->kind->name}");
                check(!isset($want[1]) || $e->field === $want[1], "$label: field {$e->field} not " . ($want[1] ?? ""));
            }
        } else {
            $got = observe($c[0], flat([Unitary::class, $method](...$args)));
            $want = numbers($c[6]);
            $bound = (float) $c[8] * $eps * (float) $c[7];
            check(count($got) === count($want), "$label: shape " . count($got) . ' vs ' . count($want));
            foreach ($want as $i => $w) {
                check(abs($got[$i] - $w) <= $bound, "$label: value $i {$got[$i]} vs $w");
            }
        }
        $rows++;
    }
    return [$rows, array_keys($seen)];
}

$root = repo_root();
[$r64, $n64] = replay($root . '/tests/fixtures/values.tsv', false);
[$r32, $n32] = replay($root . '/tests/fixtures/values_f32.tsv', true);
check($r64 > 0 && $r32 > 0, 'no replay row');
check($n64 === $n32 || count(array_diff($n64, $n32)) === 0, 'the two tables name different functions');
$names = header_functions((string) file_get_contents($root . '/capi/include/ricemath_unitary.h'));
foreach ($names as $n) {
    if (!str_ends_with($n, '_f32') && !in_array($n, $n64, true)) {
        echo "no replay data: $n (the value tables have no row for it)\n";
    }
}
echo 'replay: ', $r64 + $r32, ' rows agree (', count($n64), " functions)\n";
