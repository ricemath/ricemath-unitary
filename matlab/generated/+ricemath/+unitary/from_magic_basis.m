function result = from_magic_basis(y)
% FROM_MAGIC_BASIS Evaluate from_magic_basis.
% Usage: result = from_magic_basis(y).
% y: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('from_magic_basis', [-4], y);
end
