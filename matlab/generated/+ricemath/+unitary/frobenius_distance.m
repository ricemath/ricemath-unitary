function varargout = frobenius_distance(d, u, v)
% FROBENIUS_DISTANCE Evaluate frobenius_distance.
% Usage: result = frobenius_distance(d, u, v).
% d: integer dimension 1..16. Single/double.
% u: flat row-major complex vector (dimensionless). Single/double.
% v: flat row-major complex vector (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('frobenius_distance', [0 -Inf -Inf], d, u, v);
end
