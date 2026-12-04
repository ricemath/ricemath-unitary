function result = weyl_chamber(phases)
% WEYL_CHAMBER Evaluate weyl_chamber.
% Usage: result = weyl_chamber(phases).
% phases: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('weyl_chamber', [4], phases);
end
