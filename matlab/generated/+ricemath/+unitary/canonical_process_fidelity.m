function result = canonical_process_fidelity(c, e)
% CANONICAL_PROCESS_FIDELITY Evaluate canonical_process_fidelity.
% Usage: result = canonical_process_fidelity(c, e).
% c: real radians. Single/double.
% e: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_process_fidelity', [3 3], c, e);
end
