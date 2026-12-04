function result = special_unitary(u)
% SPECIAL_UNITARY Evaluate special_unitary.
% Usage: result = special_unitary(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('special_unitary', [-4], u);
end
