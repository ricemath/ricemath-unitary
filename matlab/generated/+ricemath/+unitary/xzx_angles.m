function result = xzx_angles(u)
% XZX_ANGLES Evaluate xzx_angles.
% Usage: result = xzx_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('xzx_angles', [-2], u);
end
