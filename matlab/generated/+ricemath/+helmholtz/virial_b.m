function varargout = virial_b(fluid, t)
% VIRIAL_B C function rm_helmholtz_virial_b.
%   Input: fluid (struct, see docs/c-api.md); t (scalar, see docs/c-api.md). Output: double scalar.
%   [RESULT, ERR] = ricemath.helmholtz.virial_b(fluid, t)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('virial_b', fluid, t);
end
