function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Write the Octave package tarball ricemath-helmholtz-<version>.tar.gz.
    %   TARBALL = BUILD_PKG(OUT_DIR, MEX_FILE) stages the package under OUT_DIR and
    %   never writes into the source tree.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version:\s*(\S+)', 'tokens', 'once');
    name = ['ricemath-helmholtz-', version{1}];
    stage = fullfile(out_dir, 'stage');
    top = fullfile(stage, 'ricemath-helmholtz');
    inst = fullfile(top, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), top);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(top, 'LICENSE-APACHE'));
    write_index(root, fullfile(top, 'INDEX'));
    tar_file = fullfile(out_dir, [name, '.tar']);
    tar(tar_file, 'ricemath-helmholtz', stage);
    gzip(tar_file);
    delete(tar_file);
    tarball = fullfile(out_dir, [name, '.tar.gz']);
end

function write_index(root, index_file)
    % Write the INDEX file from the list of gateway functions.
    [status, listed] = system(['python3 -I ', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), ...
                               ' --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed');
    end
    names = strsplit(strtrim(listed));
    handle = fopen(index_file, 'w');
    fprintf(handle, 'ricemath-helmholtz >> Helmholtz functions\nricemath.helmholtz\n');
    fprintf(handle, ' %s\n', names{:});
    fclose(handle);
end
