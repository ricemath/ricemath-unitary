function result = diamond_distance_one_qubit(u, v)
% DIAMOND_DISTANCE_ONE_QUBIT Evaluate diamond_distance_one_qubit.
% Usage: result = diamond_distance_one_qubit(u, v).
% u: matrix (dimensionless). Single/double.
% v: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('diamond_distance_one_qubit', [-2 -2], u, v);
end
