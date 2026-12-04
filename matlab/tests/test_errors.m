function test_errors()
    % Exercise fixture error kinds through both public output forms.
    % Copyright (c) 2026 Kevin J. Rice
    for narrow = [false, true]
        angle = NaN;
        if narrow
            angle = single(angle);
        end
        check_error(@() ricemath.unitary.rx(angle), 257, 'invalid_input', ...
                    'theta', 'must be finite', 'invalid input theta: must be finite');
        gate = ricemath.unitary.canonical_gate(cast(0.5, class(angle)), 0.25, 0.125);
        check_error(@() ricemath.unitary.kron_factor(gate.m), 2, 'no_value', ...
                    '', 'not a product of one-qubit operators', ...
                    'no value: not a product of one-qubit operators');
        [result, err] = ricemath.unitary.rx(cast(0, class(angle)));
        assert(isempty(err));
        assert(isequal(result.m, eye(2, class(angle))));
    end
end

function check_error(call, status, kind, field, reason, message)
    % Given a core error, both forms preserve its status, details and Display text.
    [result, err] = call();
    assert(isempty(result));
    assert(err.status == status && err.code == status && err.set == 0);
    assert(strcmp(err.kind_name, kind) && strcmp(err.field, field));
    assert(strcmp(err.reason, reason) && strcmp(err.message, message));
    assert(isequal(sort(fieldnames(err)), ...
                   sort({'status'; 'code'; 'set'; 'kind_name'; 'field'; 'reason'; 'message'})));
    caught = false;
    try
        call();
    catch exception
        caught = true;
        assert(strcmp(exception.identifier, ['ricemath:unitary:' kind]));
        assert(strcmp(exception.message, message));
    end
    assert(caught);
end

%!test
%! test_errors();

%!test % Given a failing batch element, then return its C detail and no partial result.
%! [result, err] = ricemath.unitary.u3([0, 0], [0, Inf], 0);
%! assert(isempty(result) && err.status == 513 && strcmp(err.field, 'phi'));
%! assert(strcmp(err.message, 'invalid input phi: must be finite'));
%! [result, err] = ricemath.unitary.rx([0, 1]);
%! assert(isempty(err) && isequal(size(result), [1, 2]));

%!test % Given invalid core dimensions and lengths, then two outputs retain encoded status.
%! [result, err] = ricemath.unitary.unitarity_defect(0, []);
%! assert(isempty(result) && err.status == 257 && strcmp(err.field, 'd'));
%! [result, err] = ricemath.unitary.process_fidelity(2, [1, 0, 0, 1], []);
%! assert(isempty(result) && err.status == 1025 && strcmp(err.field, 'v'));

%!test % Given a later invalid angle, when either form runs, then retain its position and text.
%! for precision = {'double', 'single'}
%!     zero = cast(0, precision{1}); bad = cast(Inf, precision{1});
%!     [result, err] = ricemath.unitary.u3(zero, zero, bad);
%!     assert(isempty(result) && err.status == 769 && err.code == 769);
%!     assert(err.set == 0 && strcmp(err.field, 'lambda'));
%!     assert(strcmp(err.reason, 'must be finite'));
%!     assert(strcmp(err.message, 'invalid input lambda: must be finite'));
%!     caught = false;
%!     try
%!         ricemath.unitary.u3(zero, zero, bad);
%!     catch exception
%!         caught = true;
%!         assert(strcmp(exception.identifier, 'ricemath:unitary:invalid_input'));
%!         assert(strcmp(exception.message, err.message));
%!     end
%!     assert(caught);
%! end

%!test % Given a C error followed by success, then no detail survives the failed call.
%! for precision = {'double', 'single'}
%!     zero = cast(0, precision{1});
%!     [result, err] = ricemath.unitary.rx(cast(NaN, precision{1}));
%!     assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
%!     [result, err] = ricemath.unitary.u3(zero, zero, zero);
%!     assert(isempty(err) && isequal(result.m, eye(2, precision{1})));
%! end
