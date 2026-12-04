function result = cphase(phi)
% CPHASE Evaluate the C library cphase function.
% Usage: result = ricemath.unitary.cphase(phi).
%   phi: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cphase', [0], phi);
end
