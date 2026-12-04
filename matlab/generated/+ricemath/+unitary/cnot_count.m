function result = cnot_count(u, tol)
% CNOT_COUNT Evaluate the C library cnot_count function.
% Usage: result = ricemath.unitary.cnot_count(u, tol).
%   u: matrix (dimensionless), single or double.
%   tol: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cnot_count', [-4 0], u, tol);
end
