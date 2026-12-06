function result = density_pt(fluid, p, t, phase)
% DENSITY_PT C function rm_helmholtz_density_pt.
%   Input: fluid (struct, see docs/c-api.md); p (scalar, see docs/c-api.md); t (scalar, see docs/c-api.md); phase (scalar, see docs/c-api.md). Output: double scalar.
%   RESULT = ricemath.helmholtz.density_pt(fluid, p, t, phase)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('density_pt', fluid, p, t, phase);
end
