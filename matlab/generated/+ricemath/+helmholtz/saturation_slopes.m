function result = saturation_slopes(fluid, t, liquid0, vapor0)
% SATURATION_SLOPES C function rm_helmholtz_saturation_slopes.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); liquid0 (scalar, see docs/c-api.md); vapor0 (scalar, see docs/c-api.md). Output: double column in C header field order.
%   RESULT = ricemath.helmholtz.saturation_slopes(fluid, t, liquid0, vapor0)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('saturation_slopes', fluid, t, liquid0, vapor0);
end
