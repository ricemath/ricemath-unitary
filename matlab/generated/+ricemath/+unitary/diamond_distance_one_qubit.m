function result = diamond_distance_one_qubit(u, v)
% DIAMOND_DISTANCE_ONE_QUBIT Evaluate the C library diamond_distance_one_qubit function.
% Usage: result = ricemath.unitary.diamond_distance_one_qubit(u, v).
%   u: matrix (dimensionless), single or double.
%   v: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('diamond_distance_one_qubit', [-2 -2], u, v);
end
