addpath('matlab/src','matlab/generated','target/matlab','matlab/tests');
setenv('RICEMATH_HELMHOLTZ_RESULTS', [pwd '/target/matlab/fixture_results.tsv']);
c = struct('critical', struct('t_c', 300, 'rho_c', 5000), 'ideal', struct('a1',1,'a2',1,'c',2.5,'power',[0.1,0.2],'planck',[1,2]), 'residual', struct('power', [0.5,1,0.5,0,0;-0.25,2,1.5,1,1], 'gauss', zeros(0,7), 'nonanalytic', zeros(0,8)));
for x = {[1;0], [0.25;0.75]}
  try
    r = ricemath.helmholtz.mixture_alpha(x{1}, {c,c}, struct('t_r',320,'rho_r',5120), 0.5, 1.25); disp('ok')
  catch e
    disp(e.message)
  end
end
