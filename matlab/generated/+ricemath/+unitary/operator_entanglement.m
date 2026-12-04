function varargout = operator_entanglement(u)
% OPERATOR_ENTANGLEMENT Evaluate operator_entanglement.
% Usage: result = operator_entanglement(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('operator_entanglement', [-4], u);
end
