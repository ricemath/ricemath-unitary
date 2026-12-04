function varargout = cnot_count(u, tol)
% CNOT_COUNT Evaluate cnot_count.
% Usage: result = cnot_count(u, tol).
% u: matrix (dimensionless). Single/double.
% tol: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('cnot_count', [-4 0], u, tol);
end
