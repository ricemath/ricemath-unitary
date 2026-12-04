function result = operator_entanglement(u)
% OPERATOR_ENTANGLEMENT Evaluate the C library operator_entanglement function.
% Usage: result = ricemath.unitary.operator_entanglement(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('operator_entanglement', [-4], u);
end
