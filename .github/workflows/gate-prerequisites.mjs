import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const gate = resolve('tools/gate.sh');
const tools = 'dotnet java javac javadoc jar R Rscript gnat gprbuild gnatformat gnatcheck gnatprove gprls c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style maturin mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc qemu-aarch64 aarch64-linux-gnu-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];

function isolated(options, check) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  try {
    for (const tool of [...tools, 'dirname', 'eslint', 'prettier']) {
      if (tool === options.missingTool) continue;
      let body = 'exit 0';
      if (tool === 'dirname') body = `printf '%s\\n' '${resolve('tools')}'`;
      if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'cargo' && options.componentsReady) body = 'case "$*" in "fmt --version"|"clippy --version") exit 0;; esac; echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'cargo' && options.missingComponent) body = `case "$*" in "${options.missingComponent} --version") exit 1;; "fmt --version"|"clippy --version") exit 0;; esac; echo "unexpected cargo invocation" >&2; exit 73`;
      if (tool === 'rustup') body = options.rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`;
      if (tool === 'perl' && options.missingModule) body = `case "$1" in -M${options.missingModule}) exit 1;; esac`;
      if (tool === 'python3' && options.missingPytest) body = 'exit 1';
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    for (const module of ['@types/node', 'typescript-eslint']) {
      if (module !== options.missingJsModule) mkdirSync(join(root, 'js-tools/node_modules', module), { recursive: true });
    }
    check({ root, bin });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function prerequisiteFailure(options, message) {
  isolated(options, ({ root, bin }) => {
    const result = spawnSync('/bin/bash', [gate], {
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js-tools') },
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  });
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    prerequisiteFailure({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before cargo`, () => {
    prerequisiteFailure({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given rustup fails, when targets are checked, then the gate reports the failure', () => {
  prerequisiteFailure({ rustupFails: true }, 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given no ${module}, when the gate runs, then it fails before cargo`, () => {
    prerequisiteFailure({ missingModule: module }, `required Perl module ${module} is missing`);
  });
}
test('Given no pytest, when the gate runs, then it fails before cargo', () => {
  prerequisiteFailure({ missingPytest: true }, 'required Python module pytest is missing');
});

for (const component of ['fmt', 'clippy']) {
  test(`Given no ${component}, when the gate runs, then it reports the missing component`, () => {
    prerequisiteFailure({ missingComponent: component }, `required Rust component ${component === 'fmt' ? 'rustfmt' : component} is not installed`);
  });
}
for (const tool of ['eslint', 'prettier']) {
  test(`Given no ${tool}, when the gate runs, then it reports the missing tool`, () => {
    prerequisiteFailure({ missingTool: tool, componentsReady: true }, `required tool ${tool} is not installed`);
  });
}
for (const module of ['@types/node', 'typescript-eslint']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing module`, () => {
    prerequisiteFailure({ missingJsModule: module, componentsReady: true }, `required JavaScript module ${module} is missing`);
  });
}

const source = readFileSync(gate, 'utf8');
function workflowCheck(content) {
  const root = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
  try {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    if (content !== null) writeFileSync(join(root, '.github/workflows/ci.yml'), content);
    const section = source.split('step "workflow actions are pinned by full commit hash"\n')[1]?.split('\nstep ')[0];
    assert.ok(section, 'the gate must check workflow action pins');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${section}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
test('Given an unpinned action, when checked, then the gate fails', () => {
  assert.equal(workflowCheck('    - uses: actions/checkout@v4\n').status, 1);
});
test('Given a full action hash and tag, when checked, then the gate passes', () => {
  const result = workflowCheck(`    - uses: actions/checkout@${'a'.repeat(40)} # v4\n`);
  assert.equal(result.status, 0, result.stderr);
});
test('Given no workflows, when checked, then the gate passes', () => {
  assert.equal(workflowCheck(null).status, 0);
});
function runnerCheck(content) {
  const root = mkdtempSync(join(tmpdir(), 'gate-runner-'));
  try {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/wheels.yml'), content);
    const section = source.split('step "workflows name no retired macOS runner (macos-13, macos-14)"\n')[1]?.split('\nstep ')[0];
    assert.ok(section, 'the gate must check for retired macOS runners');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${section}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
test('Given a workflow that names macos-13, when checked, then the gate fails', () => {
  assert.equal(runnerCheck('    runs-on: macos-13\n').status, 1);
});
test('Given a workflow that names macos-14, when checked, then the gate fails', () => {
  assert.equal(runnerCheck('    runs-on: macos-14\n').status, 1);
});
test('Given a workflow that names macos-15-intel and macos-15, when checked, then the gate passes', () => {
  const result = runnerCheck('    - { os: macos-15-intel }\n    - { os: macos-15 }\n');
  assert.equal(result.status, 0, result.stderr);
});

for (const action of [
  `actions/checkout@${'a'.repeat(39)} # v4`,
  `actions/checkout@${'a'.repeat(41)} # v4`,
  `actions/checkout@${'g'.repeat(40)} # v4`,
  `actions/checkout@${'a'.repeat(40)}`,
]) {
  test(`Given invalid action pin ${action}, when checked, then the gate fails`, () => {
    assert.equal(workflowCheck(`    - uses: ${action}\n`).status, 1);
  });
}
test('Given a reusable action path and uppercase hash, when checked, then the gate passes', () => {
  assert.equal(workflowCheck(`    uses: owner/repo/path@${'A'.repeat(40)} # v1\n`).status, 0);
});
test('Given remaining skip paths, when inspected, then they name repository files', () => {
  const skips = source.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.ok(skips.length > 0);
  for (const line of skips) assert.match(line, /SKIPPED: (no (C|JavaScript|wasm JavaScript) files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
  assert.doesNotMatch(source, /have(?:_go|_xll)?\(\)|if (?:!? )?(?:command -v|rustup target list)/);
});

test('Given XLL link commands, when compiling thread-local storage, then no compiler DLL is needed', () => {
  const section = source.split('step "XLL: cross build with -Werror"\n')[1]?.split('\nstep ')[0];
  assert.ok(section, 'the gate must cross build the XLL and its harness');
  const links = section.split('\n').filter((line) => line.startsWith('"$XLL_CC"'));
  assert.equal(links.length, 2, 'check both the XLL and its harness');
  const root = mkdtempSync(join(tmpdir(), 'gate-xll-runtime-'));
  try {
    for (const [index, line] of links.entries()) {
      const flags = line.split('$XLL_FLAGS ')[1]?.split('excel-xll/')[0].trim().split(/\s+/);
      assert.ok(flags, 'the compiler flags precede the source path');
      const output = join(root, `tls-${index}.exe`);
      const result = spawnSync('x86_64-w64-mingw32-gcc', [...flags, '-x', 'c', '-', '-o', output], {
        input: 'static _Thread_local int value; __declspec(dllexport) int *get_value(void) { return &value; } int main(void) { return *get_value(); }',
        encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status, 0, result.stderr);
      const runtime = readFileSync(output).toString('latin1').match(/libgcc_s[^\0]*\.dll/i)?.[0];
      assert.equal(runtime, undefined, 'Windows artifacts must load without a compiler runtime DLL');
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

function releaseCheck(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(root, 'CITATION.cff'), citation);
    writeFileSync(join(root, '.zenodo.json'), zenodo);
    const section = source.split('step "release files: CITATION.cff and .zenodo.json"\n')[1]?.split('\nstep ')[0];
    assert.ok(section, 'the gate must check release metadata');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${section}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given real release files, when checked, then blank owner metadata passes', () => {
  const result = releaseCheck(readFileSync('CITATION.cff', 'utf8'), readFileSync('.zenodo.json', 'utf8'));
  assert.equal(result.status, 0, result.stderr);
});
for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`Given a filled doi in ${file}, when checked, then the gate fails`, () => {
    let citation = readFileSync('CITATION.cff', 'utf8');
    const zenodo = JSON.parse(readFileSync('.zenodo.json', 'utf8'));
    if (file === 'CITATION.cff') citation += '\ndoi: "filled"\n';
    else zenodo.doi = 'filled';
    assert.equal(releaseCheck(citation, JSON.stringify(zenodo)).status, 1);
  });
}

for (const [label, change] of [
  ['mismatched title', (citation, zenodo) => { zenodo.title = 'different'; return citation; }],
  ['wrong Zenodo license', (citation, zenodo) => { zenodo.license = 'MIT'; return citation; }],
  ['filled publication date', (citation, zenodo) => { zenodo.publication_date = 'filled'; return citation; }],
  ['filled creator orcid', (citation, zenodo) => { zenodo.creators[0].orcid = 'filled'; return citation; }],
  ['filled second creator orcid', (citation, zenodo) => { zenodo.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); return citation; }],
  ['missing creators', (citation, zenodo) => { delete zenodo.creators; return citation; }],
  ['empty creators', (citation, zenodo) => { zenodo.creators = []; return citation; }],
  ['wrong CFF version', (citation) => citation.replace('cff-version: 1.2.0', 'cff-version: 1.1.0')],
  ['missing CFF title', (citation) => citation.replace(/^title:.*\n/m, '')],
  ['wrong CFF license', (citation) => citation.replace('license: "MIT OR Apache-2.0"', 'license: "MIT"')],
  ['filled CFF release date', (citation) => `${citation}\ndate-released: "filled"\n`],
  ['filled author orcid', (citation) => `${citation}\n  - orcid: "filled"\n`],
]) {
  test(`Given ${label}, when release files are checked, then the gate fails`, () => {
    const citation = readFileSync('CITATION.cff', 'utf8');
    const zenodo = JSON.parse(readFileSync('.zenodo.json', 'utf8'));
    const result = releaseCheck(change(citation, zenodo), JSON.stringify(zenodo));
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /gate: ERROR: release metadata:/);
  });
}

test('Given explicitly empty CFF owner fields, when checked, then the gate passes', () => {
  const citation = `${readFileSync('CITATION.cff', 'utf8')}\norcid: ""\ndoi: ""\ndate-released: ""\n`;
  const result = releaseCheck(citation, readFileSync('.zenodo.json', 'utf8'));
  assert.equal(result.status, 0, result.stderr);
});
test('Given invalid Zenodo JSON, when checked, then the gate fails', () => {
  assert.equal(releaseCheck(readFileSync('CITATION.cff', 'utf8'), '{').status, 1);
});
test('Given the CI workflow, when inspected, then pinned actions prepare and run the gate on both events', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.equal(workflowCheck(workflow).status, 0);
  const setup = workflow.indexOf('run: bash .github/workflows/gate-setup.sh');
  const prerequisites = workflow.indexOf('run: node --test .github/workflows/gate-prerequisites.mjs');
  const run = workflow.indexOf('run: nice -n 10 tools/gate.sh');
  assert.ok(setup >= 0 && prerequisites > setup && run > prerequisites);
  const syntax = spawnSync('/bin/bash', ['-n', '.github/workflows/gate-setup.sh'], { encoding: 'utf8', timeout: 5000 });
  assert.equal(syntax.status, 0, syntax.stderr);
});

function packageCheck(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list);
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const section = source.split('step "crates.io package: file list and size"\n')[1]?.split('\nstep ')[0];
    assert.ok(section, 'the gate must check the crates.io package');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${section}`], {
      cwd: root, encoding: 'utf8', timeout: 5000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], { encoding: 'utf8', timeout: 30000 }).stdout;

test('Given the package list of this repository, when checked, then the gate passes', () => {
  assert.match(packageList, /^src\/lib\.rs$/m);
  const result = packageCheck(packageList);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('Given an extra path in the package, when checked, then the gate fails and names it', () => {
  const result = packageCheck(`${packageList}tools/gate.sh\n`);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});
test('Given a package without LICENSE-MIT, when checked, then the gate fails', () => {
  const result = packageCheck(packageList.replace(/^LICENSE-MIT\n/m, ''));
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});
test('Given a failing cargo, when the package is checked, then the gate fails', () => {
  const result = packageCheck(packageList, 1);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /cargo package --list failed/);
});
test('Given the release workflow, when inspected, then only a tag publishes with trusted publishing and no stored token', () => {
  const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  const [before, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish && !before.includes('secrets.'));
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  for (const line of workflow.match(/uses: .*/g)) assert.match(line, /^uses: [^@\s]+@[0-9a-f]{40} # (v\d|stable)/);
  assert.equal(workflowCheck(workflow).status, 0);
  assert.match(workflow, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(workflow, /cargo package --locked/);
  assert.doesNotMatch(before, /tools\/gate\.sh/);
  assert.equal(workflow.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 2);
  assert.match(publish, /- run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
});

test('Given a tool that the gate needs, when the setup is read, then it installs the tool or the runner image has it', () => {
  const setup = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
  const image = new Set('c++ cc g++ gcc cargo rustup node perl prove podchecker python3 go'.split(' '));
  const installed = {
    dotnet: 'dotnet-sdk-10.0', java: 'openjdk-25-jdk-headless', javac: 'openjdk-25-jdk-headless', javadoc: 'openjdk-25-jdk-headless', jar: 'openjdk-25-jdk-headless',
    R: 'r-base', Rscript: 'r-base', gnat: 'gnat', gprbuild: 'gprbuild', gprls: 'gprbuild', gnatformat: 'gnatformat', gnatcheck: 'gnatcheck', gnatprove: 'spark',
    'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', gofumpt: 'gofumpt', goimports: 'goimports', 'golangci-lint': 'golangci-lint',
    mh_lint: 'miss_hit', mh_metric: 'miss_hit', mh_style: 'miss_hit', maturin: 'maturin==', mkoctfile: 'liboctave-dev',
    octave: 'octave', perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', ruff: 'ruff==', staticcheck: 'staticcheck',
    tsc: 'typescript@', wine: 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', 'qemu-aarch64': 'qemu-user', 'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu',
  };
  for (const tool of tools) {
    if (image.has(tool)) continue;
    assert.ok(installed[tool], `no setup rule for tool ${tool}`);
    assert.ok(setup.includes(installed[tool]), `the setup does not install tool ${tool}`);
  }
  for (const item of ['setuptools==', 'wheel==', 'pytest==', 'libffi-platypus-perl', 'libtest2-suite-perl',
    'eslint@', 'prettier@', 'typescript-eslint@', '@types/node@', '--manifest-path capi/Cargo.toml',
    '--manifest-path python/pyo3/Cargo.toml', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu']) {
    assert.ok(setup.includes(item), `the setup does not install ${item}`);
  }
});


test('Given Maven workflow, when inspected, then only v tags publish after universal jar replay', () => {
  const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
  assert.match(workflow, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/m);
  const publish = workflow.split(/^  publish:$/m)[1];
  assert.ok(publish);
  assert.match(publish, /^    needs: replay$/m);
  assert.match(publish, /^    if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: maven-central$/m);
  assert.match(publish, /GITHUB_REF_NAME.*== 'v' \+ version/);
  assert.match(publish, /error.code != 404/);
  assert.match(publish, /already on Maven Central; nothing to publish/);
  assert.match(publish, /if: steps.exists.outputs.found == 'false'/);
  assert.match(publish, /ERROR: Maven Central publishing requires secret/);
  assert.match(publish, /mvn -B -s "\$settings" -f java\/pom.xml -Pcentral deploy/);
  assert.doesNotMatch(workflow.split(/^  publish:$/m)[0], /secrets\.|-Pcentral| deploy/);
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const targets = text => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(match => match.slice(1));
  // Only the five normal archives of the C release also feed this package: no level builds, no Windows ARM64.
  const normal = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)\n\s+shared: \S+\n\s+static: \S+\n\s+level: baseline/g)]
    .map(match => match.slice(1, 3))
    .filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(targets(workflow), normal);
  assert.match(workflow, /matrix: &platforms/);
  assert.match(workflow, /matrix: \*platforms/);
  assert.match(workflow, /bash java\/ci.sh replay/);
  assert.match(workflow, /path: java\/src\/main\/resources\/native/);
  for (const line of workflow.match(/uses: .*/g)) {
    assert.match(line, /^uses: [^@\s]+@[0-9a-f]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  assert.equal(workflowCheck(workflow).status, 0);
});

test('Given NuGet workflow, when inspected, then only v tags publish after package replay', () => {
  const workflow = readFileSync('.github/workflows/nuget.yml', 'utf8');
  assert.match(workflow, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/m);
  const publish = workflow.split(/^  publish:$/m)[1];
  assert.ok(publish);
  assert.match(publish, /^    needs: replay$/m);
  assert.match(publish, /^    if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: nuget$/m);
  assert.match(publish, /already on NuGet; nothing to publish/);
  assert.match(publish, /ERROR: NuGet publishing requires secret NUGET_API_KEY/);
  assert.doesNotMatch(workflow.split(/^  publish:$/m)[0], /secrets\.|nuget push/);
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const targets = text => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(match => match.slice(1));
  // Only the five normal archives of the C release also feed this package: no level builds, no Windows ARM64.
  const normal = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)\n\s+shared: \S+\n\s+static: \S+\n\s+level: baseline/g)]
    .map(match => match.slice(1, 3))
    .filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(targets(workflow), normal);
  assert.match(workflow, /PackageTests\.dll/);
  for (const line of workflow.match(/uses: .*/g)) {
    assert.match(line, /^uses: [^@\s]+@[0-9a-f]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  assert.equal(workflowCheck(workflow).status, 0);
});
