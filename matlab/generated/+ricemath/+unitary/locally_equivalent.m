function result = locally_equivalent(u, v, tol)
% LOCALLY_EQUIVALENT Evaluate the C library locally_equivalent function.
% Usage: result = ricemath.unitary.locally_equivalent(u, v, tol).
% u: matrix (dimensionless). Single/double.
% v: matrix (dimensionless). Single/double.
% tol: real radians. Single/double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('locally_equivalent', [-4 -4 0], u, v, tol);
end
