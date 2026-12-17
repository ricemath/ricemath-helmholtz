function varargout = reducing_gerg(x, pure, pairs)
% REDUCING_GERG C function rm_helmholtz_reducing_gerg.
%   Input: x (vec, see docs/c-api.md); pure (shared, see docs/c-api.md); pairs (array, see docs/c-api.md). Output: struct with fields dt_dx, drho_dx, out.
%   [RESULT, ERR] = ricemath.helmholtz.reducing_gerg(x, pure, pairs)
%   One output throws ricemath:helmholtz:<kind> for a C status; two outputs return ERR.
% Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_helmholtz_call('reducing_gerg', x, pure, pairs);
end
