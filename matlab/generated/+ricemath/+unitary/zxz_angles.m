function result = zxz_angles(u)
% ZXZ_ANGLES Evaluate zxz_angles.
% Usage: result = zxz_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('zxz_angles', [-2], u);
end
