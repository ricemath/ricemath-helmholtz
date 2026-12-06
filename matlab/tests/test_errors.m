function test_errors(wrapper, args, expected)
    % TEST_ERRORS Public wrappers preserve error details in both output forms.
    %   TEST_ERRORS() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice

    if nargin == 0
        return
    end
    [result, err] = wrapper(args{:});
    assert(isempty(result));
    assert(err, expected);
    caught = false;
    try
        result = wrapper(args{:});
    catch failure
        assert(failure.identifier, ['ricemath:helmholtz:', expected.kind_name]);
        assert(failure.message, expected.message);
        caught = true;
    end
    assert(caught);
end

%!test
%! % Given an invalid scalar, when two outputs are requested, then return C details.
%! [result, err] = ricemath.helmholtz.power_terms([], -1, 1);
%! assert(isempty(result));
%! assert(err.status, 769);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'delta');
%! assert(err.reason, 'must be finite and at least 0');
%! assert(err.message, 'invalid input delta: must be finite and at least 0');

%!test
%! % Given the same C error, when one output is requested, then throw its Display text.
%! caught = false;
%! try
%!     result = ricemath.helmholtz.power_terms([], -1, 1);
%! catch err
%!     assert(err.identifier, 'ricemath:helmholtz:invalid_input');
%!     assert(err.message, 'invalid input delta: must be finite and at least 0');
%!     caught = true;
%! end
%! assert(caught);
