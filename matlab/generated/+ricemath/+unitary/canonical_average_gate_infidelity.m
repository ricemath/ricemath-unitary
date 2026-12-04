function result = canonical_average_gate_infidelity(c, e)
% CANONICAL_AVERAGE_GATE_INFIDELITY Evaluate the C library canonical_average_gate_infidelity function.
% Usage: result = ricemath.unitary.canonical_average_gate_infidelity(c, e).
%   c: real radians, single or double.
%   e: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_average_gate_infidelity', [3 3], c, e);
end
