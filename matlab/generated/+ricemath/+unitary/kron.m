function result = kron(a, b)
% KRON Evaluate kron.
% Usage: result = kron(a, b).
% a: matrix (dimensionless). Single/double.
% b: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kron', [-2 -2], a, b);
end
