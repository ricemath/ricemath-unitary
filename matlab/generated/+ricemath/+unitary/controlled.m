function result = controlled(u)
% CONTROLLED Evaluate the C library controlled function.
% Usage: result = ricemath.unitary.controlled(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('controlled', [-2], u);
end
