function result = entangling_power(u)
% ENTANGLING_POWER Evaluate the C library entangling_power function.
% Usage: result = ricemath.unitary.entangling_power(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('entangling_power', [-4], u);
end
