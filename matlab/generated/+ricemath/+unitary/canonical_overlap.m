function varargout = canonical_overlap(c, e)
% CANONICAL_OVERLAP Evaluate canonical_overlap.
% Usage: result = canonical_overlap(c, e).
% c: real radians. Single/double.
% e: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('canonical_overlap', [3 3], c, e);
end
