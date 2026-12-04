function varargout = special_unitary(u)
% SPECIAL_UNITARY Evaluate special_unitary.
% Usage: result = special_unitary(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('special_unitary', [-4], u);
end
