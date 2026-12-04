function result = magic_basis(u)
% MAGIC_BASIS Evaluate magic_basis.
% Usage: result = magic_basis(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('magic_basis', [-4], u);
end
