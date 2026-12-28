<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_unitary.h.
declare(strict_types=1);

namespace RiceMath\Unitary;

/** A 2 by 2 or 4 by 4 matrix: the real and imaginary part of each entry, row by row. */
final readonly class Matrix
{
    /** @param list<float> $data */
    public function __construct(public int $dim, public array $data)
    {
        if (count($data) !== 2 * $dim * $dim) {
            throw UnitaryException::local('data', 'a matrix needs 2 * dim * dim numbers');
        }
    }

    /** Read the matrix from C data. */
    public static function fromC(\FFI\CData $c, int $dim): self
    {
        $data = [];
        for ($r = 0; $r < $dim; $r++) {
            for ($k = 0; $k < $dim; $k++) {
                $data[] = $c->m[$r][$k]->re;
                $data[] = $c->m[$r][$k]->im;
            }
        }
        return new self($dim, $data);
    }

    /** Return the real part of one entry. */
    public function re(int $row, int $col): float
    {
        return $this->data[2 * ($row * $this->dim + $col)];
    }

    /** Return the imaginary part of one entry. */
    public function im(int $row, int $col): float
    {
        return $this->data[2 * ($row * $this->dim + $col) + 1];
    }
}

/** The result type rm_unitary_complex. */
final readonly class Complex
{
    public function __construct(
        public float $re,
        public float $im,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self($c->re, $c->im);
    }
}

/** The result type rm_unitary_euler_angles. */
final readonly class EulerAngles
{
    public function __construct(
        public float $theta,
        public float $phi,
        public float $lambda,
        public float $phase,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self($c->theta, $c->phi, $c->lambda, $c->phase);
    }
}

/** The result type rm_unitary_symmetric_eigen. */
final readonly class SymmetricEigen
{
    public function __construct(
        public array $phases,
        public array $o,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(Marshal::floats($c->phases, 4), Marshal::floats($c->o, 4));
    }
}

/** The result type rm_unitary_chamber_move. */
final readonly class ChamberMove
{
    public function __construct(
        public int $kind,
        public int $a,
        public int $b,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self($c->kind, $c->a, $c->b);
    }
}

/** The result type rm_unitary_chamber_reduction. */
final readonly class ChamberReduction
{
    public function __construct(
        public array $theta,
        public array $raw,
        public array $c,
        public array $moves,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        $moves = [];
        for ($i = 0; $i < $c->count; $i++) {
            $moves[] = ChamberMove::fromC($c->moves[$i]);
        }
        return new self(Marshal::floats($c->theta, 4), Marshal::floats($c->raw, 3), Marshal::floats($c->c, 3), $moves);
    }
}

/** The result type rm_unitary_local_factors. */
final readonly class LocalFactors
{
    public function __construct(
        public float $phase,
        public Matrix $a,
        public Matrix $b,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self($c->phase, Matrix::fromC($c->a, 2), Matrix::fromC($c->b, 2));
    }
}

/** The result type rm_unitary_kak_decomposition. */
final readonly class KakDecomposition
{
    public function __construct(
        public float $phase,
        public Matrix $a0,
        public Matrix $a1,
        public array $c,
        public Matrix $b0,
        public Matrix $b1,
    ) {
    }

    /** Read the result from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self($c->phase, Matrix::fromC($c->a0, 2), Matrix::fromC($c->a1, 2), Marshal::floats($c->c, 3), Matrix::fromC($c->b0, 2), Matrix::fromC($c->b1, 2));
    }
}

/** The results of specialUnitary. */
final readonly class SpecialUnitaryResult
{
    public function __construct(
        public Matrix $x,
        public float $g,
    ) {
    }
}
