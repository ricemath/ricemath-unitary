function test_part1()
    % Check generated bindings against one native Rust fixture-results run.
    % Usage: test('test_part1.m'). Inputs and expected bits come from the Rust run.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given three modules, when called, then match bits from one Rust run.
%! lines = strsplit(fileread(getenv('RICEMATH_UNITARY_RESULTS')), '\n');
%! names = {'rx', 'makhlin_from_weyl', 'three_cnot_angles'};
%! for precision = {'f64', 'f32'}
%!     for name = names
%!         prefix = sprintf('R\t%s\t%s\t', precision{1}, name{1});
%!         row = lines{find(strncmp(lines, prefix, numel(prefix)), 1)};
%!         cols = strsplit(row, '\t');
%!         bits = uint64(sscanf(cols{5}, '%16lx,'));
%!         args = typecast(bits, 'double');
%!         expected = uint64(sscanf(cols{7}, '%16lx,'));
%!         if strcmp(precision{1}, 'f32'), args = single(args); end
%!         if strcmp(name{1}, 'rx'), args = {args(1)}; else, args = {args(:)}; end
%!         result = feval(['ricemath.unitary.' name{1}], args{:});
%!         if isstruct(result), result = reshape([real(result.m.'); imag(result.m.')], [], 1); end
%!         assert(typecast(double(result(:)), 'uint64')(:), expected(:));
%!     end
%! end

%!test
%! % Given broadcast angles, when evaluated, then preserve the expanded shape.
%! result = ricemath.unitary.u3(single([0.1; 0.2]), single([0.3, 0.4, 0.5]), 0);
%! assert(size(result), [2, 3]);
%! assert(isa(result(1).m, 'single'));
%! assert(result(2, 3).m, ricemath.unitary.u3(single(0.2), single(0.5), single(0)).m);

%!test
%! % Given invalid input, when evaluated, then throw the C kind identifier.
%! try
%!     ricemath.unitary.rx(NaN);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:unitary:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'theta')));
%! end

%!test
%! % Given generated names, when enumerated, then every name has a wrapper.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! [status, names] = system(['python3 -I ' fullfile(root, 'tools/matlab/gen_mex.py') ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(names), '\n');
%! for k = 1:numel(names)
%!     assert(exist(fullfile(root, 'matlab/generated/+ricemath/+unitary', [names{k} '.m']), 'file'), 2);
%! end
%! version = regexp(fileread(fullfile(root, 'Cargo.toml')), 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.unitary.version(), version{1});
%! assert(sort(ricemath_unitary_mex('functions')), sort(names(:)));
