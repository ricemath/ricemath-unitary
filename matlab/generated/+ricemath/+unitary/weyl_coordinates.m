function result = weyl_coordinates(u)
% WEYL_COORDINATES Evaluate weyl_coordinates.
% Usage: result = weyl_coordinates(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('weyl_coordinates', [-4], u);
end
