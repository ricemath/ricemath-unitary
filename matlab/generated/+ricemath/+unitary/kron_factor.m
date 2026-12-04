function result = kron_factor(u)
% KRON_FACTOR Evaluate kron_factor.
% Usage: result = kron_factor(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kron_factor', [-4], u);
end
