<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Any notice, warning or deprecation is a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    throw new ErrorException($msg, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Stop with exit code 1 and a message when a check fails. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the root folder of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/**
 * Return the C function names of the headers, without the prefix.
 *
 * @return list<string>
 */
function header_functions(string $text): array
{
    $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
    preg_match_all('~^(?:int32_t|const char \*)\s*rm_unitary_(\w+)\(~m', $text, $m);
    return array_values(array_unique($m[1]));
}

/** Return the snake_case name in lowerCamelCase. */
function camel(string $name): string
{
    $parts = explode('_', $name);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}
