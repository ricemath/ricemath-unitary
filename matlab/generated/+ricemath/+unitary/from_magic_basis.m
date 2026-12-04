function varargout = from_magic_basis(y)
% FROM_MAGIC_BASIS Evaluate from_magic_basis.
% Usage: result = from_magic_basis(y).
% y: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('from_magic_basis', [-4], y);
end
