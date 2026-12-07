% EXAMPLE Typical calls of the ricemath.helmholtz functions, with one error.
%   The folders matlab/src, matlab/generated and the MEX file must be on the path.
% Copyright (c) 2026 Kevin J. Rice

anc = [-7.8, 1; 1.2, 1.5];
pw = [0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1];
fprintf('version %s\n', ricemath.helmholtz.version());
fprintf('ancillary_pressure %.12g\n', ricemath.helmholtz.ancillary_pressure(anc, 300, 4e6, 280));
fprintf('ancillary_liquid_density %.12g\n', ...
        ricemath.helmholtz.ancillary_liquid_density(anc, 300, 1e4, 280));
fprintf('surface_tension %.12g\n', ricemath.helmholtz.surface_tension(anc, 300, 280));
fprintf('power_terms %.12g %.12g %.12g %.12g %.12g %.12g\n', ...
        ricemath.helmholtz.power_terms(pw, 0.8, 1.2));
[result, err] = ricemath.helmholtz.power_terms([], -1, 1);
fprintf('error: empty %d status %d kind %s\n', isempty(result), err.status, err.kind_name);
fprintf('message: %s\n', err.message);
