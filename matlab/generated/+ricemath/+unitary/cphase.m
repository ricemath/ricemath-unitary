function varargout = cphase(phi)
% CPHASE Evaluate cphase.
% Usage: result = cphase(phi).
% phi: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('cphase', [0], phi);
end
