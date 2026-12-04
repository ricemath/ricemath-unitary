function result = entangling_power(u)
% ENTANGLING_POWER Evaluate entangling_power.
% Usage: result = entangling_power(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('entangling_power', [-4], u);
end
