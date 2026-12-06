function result = density_pt(fluid, p, t, phase)
% DENSITY_PT C function rm_helmholtz_density_pt.
%   Input: fluid (scalar struct with C header field names); p (real scalar); t (real scalar); phase (real scalar). Output: double scalar.
%   RESULT = ricemath.helmholtz.density_pt(fluid, p, t, phase)
%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_helmholtz_call('density_pt', fluid, p, t, phase);
end
