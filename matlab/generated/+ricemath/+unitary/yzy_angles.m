function result = yzy_angles(u)
% YZY_ANGLES Evaluate the C library yzy_angles function.
% Usage: result = ricemath.unitary.yzy_angles(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('yzy_angles', [-2], u);
end
