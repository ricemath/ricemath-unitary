<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Unitary\ErrorKind;
use RiceMath\Unitary\Matrix;
use RiceMath\Unitary\Unitary;
use RiceMath\Unitary\UnitaryException;

/** Return the exception that a call throws, or fail. */
function thrown(callable $call): UnitaryException
{
    try {
        $call();
    } catch (UnitaryException $e) {
        return $e;
    }
    check(false, 'no exception');
    throw new LogicException('unreachable');
}

$e = thrown(static fn () => Unitary::rx(NAN));
check($e->kind === ErrorKind::InvalidInput, 'kind of rx(NAN)');
check($e->field === 'theta', 'field of rx(NAN): ' . $e->field);
check($e->reason !== '', 'reason of rx(NAN)');
check($e->argumentIndex === 0, 'argument index of rx(NAN)');
check($e instanceof RuntimeException, 'the exception is a RuntimeException');

$e = thrown(static fn () => Unitary::unitarityDefect(0, []));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'd', 'd = 0 is refused: ' . $e->getMessage());
check($e->argumentIndex === 0, 'argument index of d');

$e = thrown(static fn () => Unitary::weylCoordinates(new Matrix(2, array_fill(0, 8, 0.0))));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'u', 'a 2 by 2 matrix for a 4 by 4 call');
$e = thrown(static fn () => Unitary::makhlinFromWeyl([0.0, 0.0]));
check($e->field === 'c', 'a short list is refused before the call');
$e = thrown(static fn () => Unitary::unitarityDefect(2, [1.0, 'x']));
check($e->field === 'u', 'a value that is not a number is refused');
$e = thrown(static fn () => new Matrix(2, [1.0]));
check($e->field === 'data', 'a short matrix is refused');

// The same error in the float form, and no state between calls.
$e = thrown(static fn () => Unitary::rxF32(INF));
check($e->kind === ErrorKind::InvalidInput, 'float form error');
check(Unitary::rx(0.0)->re(0, 0) === 1.0, 'a call after an error works');
check(Unitary::version() !== '', 'version text');
echo "errors: ok\n";
