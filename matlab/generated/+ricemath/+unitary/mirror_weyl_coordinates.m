function result = mirror_weyl_coordinates(u)
% MIRROR_WEYL_COORDINATES Evaluate the C library mirror_weyl_coordinates function.
% Usage: result = ricemath.unitary.mirror_weyl_coordinates(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('mirror_weyl_coordinates', [-4], u);
end
