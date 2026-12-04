function result = average_gate_infidelity(d, u, v)
% AVERAGE_GATE_INFIDELITY Evaluate average_gate_infidelity.
% Usage: result = average_gate_infidelity(d, u, v).
% d: integer dimension 1..16. Single/double.
% u: flat row-major complex vector (dimensionless). Single/double.
% v: flat row-major complex vector (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('average_gate_infidelity', [0 -Inf -Inf], d, u, v);
end
