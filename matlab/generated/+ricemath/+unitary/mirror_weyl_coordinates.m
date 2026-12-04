function varargout = mirror_weyl_coordinates(u)
% MIRROR_WEYL_COORDINATES Evaluate mirror_weyl_coordinates.
% Usage: result = mirror_weyl_coordinates(u).
% u: matrix (dimensionless). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('mirror_weyl_coordinates', [-4], u);
end
