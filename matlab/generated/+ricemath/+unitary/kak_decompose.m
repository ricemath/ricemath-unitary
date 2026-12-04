function varargout = kak_decompose(u)
% KAK_DECOMPOSE Evaluate kak_decompose.
% Usage: result = kak_decompose(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('kak_decompose', [-4], u);
end
