function result = cphase(phi)
% CPHASE Evaluate cphase.
% Usage: result = cphase(phi).
% phi: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cphase', [0], phi);
end
