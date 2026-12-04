function result = symmetric_unitary_eigen(m)
% SYMMETRIC_UNITARY_EIGEN Evaluate symmetric_unitary_eigen.
% Usage: result = symmetric_unitary_eigen(m).
% m: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('symmetric_unitary_eigen', [-4], m);
end
