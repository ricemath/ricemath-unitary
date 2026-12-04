function varargout = magic_basis(u)
% MAGIC_BASIS Evaluate magic_basis.
% Usage: result = magic_basis(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('magic_basis', [-4], u);
end
