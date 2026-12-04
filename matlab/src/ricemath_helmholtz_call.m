function result = ricemath_helmholtz_call(name, varargin)
    % RICEMATH_HELMHOLTZ_CALL Dispatch a generated wrapper to the MEX gateway.
    %   RESULT = RICEMATH_HELMHOLTZ_CALL(NAME, ...) preserves C helper results.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_mex(name, varargin{:});
end
