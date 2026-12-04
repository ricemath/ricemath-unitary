function result = cnot_count(u, tol)
% CNOT_COUNT Evaluate cnot_count.
% Usage: result = cnot_count(u, tol).
% u: matrix (dimensionless). Single/double.
% tol: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cnot_count', [-4 0], u, tol);
end
