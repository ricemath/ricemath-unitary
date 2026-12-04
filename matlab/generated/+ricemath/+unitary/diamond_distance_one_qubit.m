function varargout = diamond_distance_one_qubit(u, v)
% DIAMOND_DISTANCE_ONE_QUBIT Evaluate diamond_distance_one_qubit.
% Usage: result = diamond_distance_one_qubit(u, v).
% u: matrix (dimensionless). Single/double.
% v: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('diamond_distance_one_qubit', [-2 -2], u, v);
end
