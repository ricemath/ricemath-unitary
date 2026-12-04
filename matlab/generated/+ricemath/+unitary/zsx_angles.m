function result = zsx_angles(u)
% ZSX_ANGLES Evaluate zsx_angles.
% Usage: result = zsx_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('zsx_angles', [-2], u);
end
