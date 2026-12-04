function result = zxz_angles(u)
% ZXZ_ANGLES Evaluate the C library zxz_angles function.
% Usage: result = ricemath.unitary.zxz_angles(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('zxz_angles', [-2], u);
end
