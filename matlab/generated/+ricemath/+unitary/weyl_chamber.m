function result = weyl_chamber(phases)
% WEYL_CHAMBER Evaluate the C library weyl_chamber function.
% Usage: result = ricemath.unitary.weyl_chamber(phases).
%   phases: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('weyl_chamber', [4], phases);
end
