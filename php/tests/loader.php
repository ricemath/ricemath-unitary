<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Unitary\ErrorKind;
use RiceMath\Unitary\Library;
use RiceMath\Unitary\UnitaryException;

$root = repo_root();
$name = Library::fileName();
$empty = $root . '/target/php/loader-empty';
$copy = $root . '/target/php/loader-copy';
foreach ([$empty, $copy] as $dir) {
    if (!is_dir($dir)) {
        mkdir($dir, 0777, true);
    }
}
$built = getenv('RICEMATH_UNITARY_LIB') ?: $root . '/target/release/' . $name;
check(is_file($built), "the built library is missing: $built");
copy($built, $copy . '/' . $name);

// Order of the places.
$list = Library::candidates('/x/env.so', '/y/lib');
check($list[0] === '/x/env.so' && str_starts_with($list[1], '/y/lib') && $list[2] === $name, 'order of places');
check(count(Library::candidates(null, '/y/lib')) === 2, 'no environment value, two places');

// Nothing works: the exception names what was tried.
try {
    Library::load('/no/such/place.so', $empty);
    check(false, 'a missing library did not throw');
} catch (UnitaryException $e) {
    check($e->kind === ErrorKind::Load, 'kind Load');
    foreach (['/no/such/place.so', $empty, $name] as $must) {
        check(str_contains($e->reason, $must), "the message does not name $must: {$e->reason}");
    }
}

// The environment value first, then the folder lib/.
check(Library::load($built, $empty)->rm_unitary_version() !== '', 'environment value');
check(Library::load('/no/such/place.so', $copy)->rm_unitary_version() !== '', 'folder lib/');
check(Library::load('', $copy)->rm_unitary_version() !== '', 'empty environment value');
echo "loader: ok\n";
