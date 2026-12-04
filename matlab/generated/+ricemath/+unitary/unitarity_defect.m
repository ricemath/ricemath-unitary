function result = unitarity_defect(d, u)
% UNITARITY_DEFECT Evaluate unitarity_defect.
% Usage: result = unitarity_defect(d, u).
% d: integer dimension 1..16. Single/double.
% u: flat row-major complex vector (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('unitarity_defect', [0 -Inf], d, u);
end
