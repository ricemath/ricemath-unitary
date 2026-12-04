function varargout = zsx_angles(u)
% ZSX_ANGLES Evaluate zsx_angles.
% Usage: result = zsx_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('zsx_angles', [-2], u);
end
