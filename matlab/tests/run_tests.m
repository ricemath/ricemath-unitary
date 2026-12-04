function failures = run_tests()
    % Run every MATLAB/Octave binding test and return the failure count.
    % Usage: exit(run_tests()).
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'verbose');
        failures = failures + total - passed;
    end
end
