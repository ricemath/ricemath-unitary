function result = psx_angles(u)
% PSX_ANGLES Evaluate the C library psx_angles function.
% Usage: result = ricemath.unitary.psx_angles(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('psx_angles', [-2], u);
end
