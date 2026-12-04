function result = operator_entanglement(u)
% OPERATOR_ENTANGLEMENT Evaluate operator_entanglement.
% Usage: result = operator_entanglement(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('operator_entanglement', [-4], u);
end
