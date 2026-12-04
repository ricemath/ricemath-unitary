function varargout = u3_angles(u)
% U3_ANGLES Evaluate u3_angles.
% Usage: result = u3_angles(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('u3_angles', [-2], u);
end
