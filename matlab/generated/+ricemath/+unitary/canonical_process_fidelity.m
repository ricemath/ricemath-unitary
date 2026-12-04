function result = canonical_process_fidelity(c, e)
% CANONICAL_PROCESS_FIDELITY Evaluate the C library canonical_process_fidelity function.
% Usage: result = ricemath.unitary.canonical_process_fidelity(c, e).
%   c: real radians, single or double.
%   e: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_process_fidelity', [3 3], c, e);
end
