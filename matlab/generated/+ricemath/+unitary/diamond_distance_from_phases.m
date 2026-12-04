function varargout = diamond_distance_from_phases(phases)
% DIAMOND_DISTANCE_FROM_PHASES Evaluate diamond_distance_from_phases.
% Usage: result = diamond_distance_from_phases(phases).
% phases: real phase vector (radians). Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('diamond_distance_from_phases', [Inf], phases);
end
