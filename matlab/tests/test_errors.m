function test_errors()
    % Exercise fixture error kinds through both public output forms.
    % Copyright (c) 2026 Kevin J. Rice
    for narrow = [false, true]
        angle = NaN;
        if narrow
            angle = single(angle);
        end
        check_error(@() ricemath.unitary.rx(angle), 257, invalid_input, ...
                    theta, must
