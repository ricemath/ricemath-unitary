function varargout = kron(a, b)
% KRON Evaluate kron.
% Usage: result = kron(a, b).
% a: matrix (dimensionless). Single/double.
% b: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('kron', [-2 -2], a, b);
end
