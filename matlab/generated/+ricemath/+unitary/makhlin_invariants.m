function varargout = makhlin_invariants(u)
% MAKHLIN_INVARIANTS Evaluate makhlin_invariants.
% Usage: result = makhlin_invariants(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('makhlin_invariants', [-4], u);
end
