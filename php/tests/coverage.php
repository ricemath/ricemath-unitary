<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

/**
 * Return the functions that have no call in the wrapper and no line in the table.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function uncovered(array $names, string $wrapper, array $reasons): array
{
    $missing = [];
    foreach ($names as $n) {
        if (!str_contains($wrapper, "->rm_unitary_{$n}(") && !isset($reasons["rm_unitary_$n"])) {
            $missing[] = $n;
        }
    }
    return $missing;
}

$root = repo_root();
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    $names = array_merge($names, header_functions((string) file_get_contents($header)));
}
$names = array_values(array_unique($names));
check($names !== [], 'no function found in the C headers');

$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    check(in_array(substr($parts[0], strlen('rm_unitary_')), $names, true), "{$parts[0]} is not in the headers");
    $reasons[$parts[0]] = $parts[1];
}

$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/Unitary.php');
$missing = uncovered($names, $wrapper, $reasons);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));

// A header function with no call must fail the check and be named.
$fake = uncovered([...$names, 'fake_bulk_call'], $wrapper, $reasons);
check($fake === ['fake_bulk_call'], 'the coverage check did not name a function with no call');

// Each method that the wrapper has must exist as a PHP method.
foreach ($names as $n) {
    if (!isset($reasons["rm_unitary_$n"]) && $n !== 'version') {
        check(method_exists(RiceMath\Unitary\Unitary::class, camel($n)), "no method for $n");
    }
}
echo 'coverage: ', count($names), " header functions checked, all covered\n";
