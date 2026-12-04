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
