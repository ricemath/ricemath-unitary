function result = trace_overlap(d, u, v)
% TRACE_OVERLAP Evaluate trace_overlap.
% Usage: result = trace_overlap(d, u, v).
% d: integer dimension 1..16. Single/double.
% u: flat row-major complex vector (dimensionless). Single/double.
% v: flat row-major complex vector (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('trace_overlap', [0 -Inf -Inf], d, u, v);
end
