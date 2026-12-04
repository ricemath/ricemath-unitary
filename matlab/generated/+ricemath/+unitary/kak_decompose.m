function result = kak_decompose(u)
% KAK_DECOMPOSE Evaluate kak_decompose.
% Usage: result = kak_decompose(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kak_decompose', [-4], u);
end
