addpath('matlab/src','matlab/generated','debug-scratch/m','matlab/tests');
c = struct('critical', struct('t_c', 300, 'rho_c', 5000), 'ideal', struct('a1',1,'a2',1,'c',2.5,'power',[0.1,0.2],'planck',[1,2]), 'residual', struct('power', [0.5,1,0.5,0,0;-0.25,2,1.5,1,1], 'gauss', zeros(0,7), 'nonanalytic', zeros(0,8)));
for t = [320 300 1e-3 1e5]
  try
    r = ricemath.helmholtz.mixture_alpha([1], {c}, struct('t_r',t,'rho_r',5120), 0.5, 1.25); disp('ok')
  catch e
    disp(e.message)
  end
  try
    r = ricemath.helmholtz.mixture_alpha_f32([1], {c}, struct('t_r',t,'rho_r',5120), 0.5, 1.25); disp('ok32')
  catch e
    disp(e.message)
  end
end
