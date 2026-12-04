function result = xyx_angles(u)
% XYX_ANGLES Evaluate the C library xyx_angles function.
% Usage: result = ricemath.unitary.xyx_angles(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('xyx_angles', [-2], u);
end
