function result = canonical_average_gate_infidelity(c, e)
% CANONICAL_AVERAGE_GATE_INFIDELITY Evaluate canonical_average_gate_infidelity.
% Usage: result = canonical_average_gate_infidelity(c, e).
% c: real radians. Single/double.
% e: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_average_gate_infidelity', [3 3], c, e);
end
