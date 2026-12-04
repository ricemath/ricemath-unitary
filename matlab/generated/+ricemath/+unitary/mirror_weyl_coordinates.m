function result = mirror_weyl_coordinates(u)
% MIRROR_WEYL_COORDINATES Evaluate mirror_weyl_coordinates.
% Usage: result = mirror_weyl_coordinates(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('mirror_weyl_coordinates', [-4], u);
end
