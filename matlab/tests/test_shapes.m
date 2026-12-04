function test_shapes()
    % Check slice input shapes, native Rust result bits, and error identifiers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test % Given slice wrappers, when called, then match one native Rust run in both precisions.
%! % Expected bits recorded from Rust unitarity_defect(2, half), trace_overlap(2, u, v),
%! % both distances(2, u, v), diamond_distance_from_phases([0, .75]), and three fidelities.
%! % u = [0, 1, i, 0], v = [0, 1, .6+.8i, 0], half = [0, .5, i, 0], row-major.
%! expected = { ...
};;
%! names = {'unitarity_defect', 'trace_overlap', 'frobenius_distance', ...
%!          'phase_invariant_distance', 'diamond_distance_from_phases', ...
%!          'process_fidelity', 'average_gate_fidelity', 'average_gate_infidelity'};
%! for p = 1:2
%!     u = [0, 1, 1i, 0]; v = [0; 1; .6+.8i; 0]; half = [0, .5, 1i, 0];
%!     phases = [0; .75];
%!     if p == 2, u = single(u); v = single(v); half = single(half); phases = single(phases); end
%!     args = {{2, half}, {2, u, v}, {2, u, v}, {2, u, v}, ...
%!             {phases}, {2, u, v}, {2, u, v}, {2, u, v}};
%!     actual = [];
%!     for k = 1:numel(names)
%!         result = feval(['ricemath.unitary.' names{k}], args{k}{:});
%!         if p == 2
%!             if isstruct(result), assert(isa(result.re, 'single'));
%!             else, assert(isa(result, 'single')); end
%!         end
%!         if isstruct(result), result = [result.re, result.im]; end
%!         actual = [actual, double(result)];
%!     end
%!     bits = cellstr(lower(dec2hex(typecast(actual, 'uint64'), 16)));
%!     assert(bits(:), expected(p, :).');
%! end

%!test % Given each slice wrapper, when length is wrong, then throw invalid_input.
%! names = {'unitarity_defect', 'trace_overlap', 'frobenius_distance', ...
%!          'phase_invariant_distance', 'process_fidelity', ...
%!          'average_gate_fidelity', 'average_gate_infidelity', 'diamond_distance_from_phases'};
%! for p = {'double', 'single'}
%!     for k = 1:numel(names)
%!         bad = cast(zeros(1, 3), p{1}); good = cast([1, 0, 0, 1], p{1});
%!         if k == 1, args = {2, bad};
%!         elseif k == 8, args = {cast(zeros(0, 1), p{1})};
%!         else, args = {2, good, bad}; end
%!         try, feval(['ricemath.unitary.' names{k}], args{:});
%!             error('test:missing', 'Expected invalid input');
%!         catch fault, assert(fault.identifier, 'ricemath:unitary:invalid_input'); end
%!     end
%! end
