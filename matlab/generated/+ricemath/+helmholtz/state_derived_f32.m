function varargout = state_derived_f32(fluid, t, rho)
% STATE_DERIVED_F32 C function rm_helmholtz_state_derived_f32.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md); rho (scalar, see docs/c-api.md). Output: single column.
%   [RESULT, ERR] = ricemath.helmholtz.state_derived_f32(fluid, t, rho)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('state_derived_f32', fluid, t, rho);
end
