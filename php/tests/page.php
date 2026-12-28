<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Unitary\Unitary;

$root = repo_root();
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(str_contains($page, "\n## Release notes"), 'no Release notes');

// Each function of the headers is on the page, in a section and in the table.
$names = header_functions((string) file_get_contents($root . '/capi/include/ricemath_unitary.h'));
$tsv = (string) file_get_contents(dirname(__DIR__) . '/not-in-this-package.tsv');
foreach ($names as $n) {
    if (str_ends_with($n, '_f32') || str_contains($tsv, "rm_unitary_$n\t") || $n === 'version') {
        continue;
    }
    $m = camel($n);
    check(str_contains($page, "### `$m`"), "no section for $m");
    check(preg_match('~^\| `' . $m . '`~m', $page) === 1, "no table line for $m");
    if (in_array($n . '_f32', $names, true)) {
        check(str_contains($page, "`{$m}F32`"), "the float form of $m is not on the page");
    }
}
foreach (explode("\n", $tsv) as $line) {
    if ($line !== '') {
        check(str_contains($page, '`' . explode("\t", $line)[0] . '`'), "$line is not on the page");
    }
}

// The example and its output come from the page.
preg_match('~## Example.*?```php\n(.*?)```~s', $page, $code);
preg_match('~<!-- expected output of the example -->\n\n```text\n(.*?)```~s', $page, $out);
check(isset($code[1], $out[1]), 'the example or its output is missing on the page');
$dir = $root . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$script = str_replace(
    "require __DIR__ . '/vendor/autoload.php';",
    "require '" . dirname(__DIR__) . "/src/autoload.php';",
    $code[1]
);
check($script !== $code[1], 'the example does not load the package with vendor/autoload.php');
file_put_contents($dir . '/example.php', $script);
$cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $dir . '/example.php'];
$proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
check(is_resource($proc), 'cannot start php');
$stdout = (string) stream_get_contents($pipes[1]);
$stderr = (string) stream_get_contents($pipes[2]);
$status = proc_close($proc);
check($status === 0 && $stderr === '', "the example failed: $stderr");
check($stdout === $out[1], "the example output differs.\nExpected:\n{$out[1]}Got:\n$stdout");
check(Unitary::version() !== '', 'version');
echo "page: ok\n";
