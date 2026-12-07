function [result, err] = ricemath_helmholtz_call(name, varargin)
    % RICEMATH_HELMHOLTZ_CALL Dispatch a generated wrapper to the MEX gateway.
    %   RESULT = RICEMATH_HELMHOLTZ_CALL(NAME, ...) throws on a C status.
    %   [RESULT, ERR] = RICEMATH_HELMHOLTZ_CALL(NAME, ...) never throws for a C
    %   status: RESULT is empty and ERR holds the status and detail fields.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    try
        result = ricemath_helmholtz_mex(name, varargin{:});
    catch caught
        err = status_error(caught);
        if isempty(err)
            rethrow(caught);
        elseif nargout < 2
            error(caught.identifier, '%s', err.message);
        end
        result = [];
    end
end

function err = status_error(caught)
    % Build the error struct of a C status, or [] for any other error.
    err = [];
    start = strfind(caught.message, ['RM_STATUS', char(9)]);
    if isempty(start)
        return
    end
    parts = strsplit(caught.message(start(1):end), char(9), 'CollapseDelimiters', false);
    if numel(parts) ~= 10
        return
    end
    kind = regexprep(caught.identifier, '^ricemath:helmholtz:', '');
    set = str2double(parts{3});
    err = struct('status', str2double(parts{2}), 'kind_name', kind, ...
                 'message', '', 'field', parts{9}, 'reason', parts{10});
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for idx = 1:numel(names)
        if bitand(set, 2^(idx - 1))
            err.(names{idx}) = str2double(parts{3 + idx});
        end
    end
    err.message = display_text(err);
end

function text = display_text(err)
    % Words of the Rust Display text; numbers use the shortest %.17g text that reads back.
    text = strrep(err.kind_name, '_', ' ');
    if strcmp(err.kind_name, 'invalid_input') && ~isempty(err.field)
        text = sprintf('%s %s', text, err.field);
    end
    text = sprintf('%s: %s', text, err.reason);
    if isfield(err, 'expected') && isfield(err, 'found')
        text = sprintf('%s (expected %s, found %s)', text, ...
                       shortest(err.expected), shortest(err.found));
    end
end

function text = shortest(value)
    % The shortest %.17g text that reads back the same value.
    for digits = 1:17
        text = sprintf('%.*g', digits, value);
        if str2double(text) == value
            return
        end
    end
end
