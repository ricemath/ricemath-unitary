function result = cnot_count_from_weyl(c, tol)
% CNOT_COUNT_FROM_WEYL Evaluate the C library cnot_count_from_weyl function.
% Usage: result = ricemath.unitary.cnot_count_from_weyl(c, tol).
%   c: real radians, single or double.
%   tol: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cnot_count_from_weyl', [3 0], c, tol);
end
