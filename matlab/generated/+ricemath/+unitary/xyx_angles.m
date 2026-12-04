function varargout = xyx_angles(u)
% XYX_ANGLES Evaluate xyx_angles.
% Usage: result = xyx_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('xyx_angles', [-2], u);
end
