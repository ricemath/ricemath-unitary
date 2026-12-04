function varargout = ry(theta)
% RY Evaluate ry.
% Usage: result = ry(theta).
% theta: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('ry', [0], theta);
end
