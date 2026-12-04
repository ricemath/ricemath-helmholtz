import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const gate = resolve('tools/gate.sh');
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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
      if (tool === 'rustup') body = options.rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`;
      if (tool === 'perl' && options.missingModule) body = `case "$1" in -M${options.missingModule}) exit 1;; esac`;
      if (tool === 'python3' && options.missingPytest) body = 'exit 1';
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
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
