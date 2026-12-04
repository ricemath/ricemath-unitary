function varargout = kron_factor(u)
% KRON_FACTOR Evaluate kron_factor.
% Usage: result = kron_factor(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('kron_factor', [-4], u);
end
