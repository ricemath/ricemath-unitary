function varargout = u3(theta, phi, lambda)
% U3 Evaluate u3.
% Usage: result = u3(theta, phi, lambda).
% theta: real radians. Single/double.
% phi: real radians. Single/double.
% lambda: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('u3', [0 0 0], theta, phi, lambda);
end
