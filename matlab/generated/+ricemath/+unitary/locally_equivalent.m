function varargout = locally_equivalent(u, v, tol)
% LOCALLY_EQUIVALENT Evaluate locally_equivalent.
% Usage: result = locally_equivalent(u, v, tol).
% u: matrix (dimensionless). Single/double.
% v: matrix (dimensionless). Single/double.
% tol: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('locally_equivalent', [-4 -4 0], u, v, tol);
end
