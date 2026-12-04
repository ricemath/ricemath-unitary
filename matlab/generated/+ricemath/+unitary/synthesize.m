function result = synthesize(u)
% SYNTHESIZE Evaluate synthesize.
% Usage: result = synthesize(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('synthesize', [-4], u);
end
