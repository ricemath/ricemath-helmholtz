// Given the output of wasm/build-npm.sh, when wasm/js is packed with npm pack and the tarball is installed
// offline into a temporary folder, then load() with no argument and load(bytes) give the recorded fixture bits.
// Usage: node --test wasm/tests/package.mjs, after wasm/build-npm.sh and the fixture_results example
// (RICEMATH_HELMHOLTZ_RESULTS names the results file; default target/wasm/fixture_results.tsv).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const fixtures = process.env.RICEMATH_HELMHOLTZ_RESULTS || join(root, 'target/wasm/fixture_results.tsv');
const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
const npm = (args, cwd) => execFileSync('npm', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

const buffer = new DataView(new ArrayBuffer(8));
const encode = values => values.length ? values.map(value => {
  buffer.setFloat64(0, value, true); return buffer.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(',') : '-';
const decode = text => text === '-' ? [] : text.split(',').map(hex => {
  buffer.setBigUint64(0, BigInt(`0x${hex}`), true); return buffer.getFloat64(0, true);
});

test('package.json is public, versioned as the crate, and lists the shipped files', async () => {
  assert.equal('private' in pkg, false);
  assert.equal(pkg.name, '@ricemath/helmholtz');
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"$/m)?.[1]);
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'helmholtz.d.ts', 'helmholtz.js', 'helmholtz.wasm']);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.equal(pkg.engines.node, '>=22');
});

test('package.json repository, homepage, bugs, keywords and version match the repository', async () => {
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository = "([^"]+)"$/m)?.[1];
  assert.ok(repository, 'Cargo.toml has no repository field');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'field repository.url must equal "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repository), 'field homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repository), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"$/m)?.[1], 'field version must equal the Cargo.toml version');
});

test('build-npm.sh output: module and licence files are staged in wasm/js', async () => {
  const wasm = await readFile(join(js, 'helmholtz.wasm'));
  assert.ok(WebAssembly.validate(wasm), 'wasm/js/helmholtz.wasm is not a valid module; run wasm/build-npm.sh');
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    assert.equal(await readFile(join(js, file), 'utf8'), await readFile(join(root, file), 'utf8'), file);
  const ignored = execFileSync('git', ['-C', root, 'check-ignore', 'wasm/js/helmholtz.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], { encoding: 'utf8' });
  assert.equal(ignored.trim().split('\n').length, 4);
});

test('npm pack tarball installs offline; load() and load(bytes) match the fixture results', async () => {
  const tmp = await mkdtemp(join(tmpdir(), 'helmholtz-npm-'));
  try {
    const [packed] = JSON.parse(npm(['pack', '--json', '--pack-destination', tmp], js));
    const listed = packed.files.map(f => f.path).sort();
    assert.ok(listed.includes('helmholtz.wasm'), 'tarball has no helmholtz.wasm');
    assert.deepEqual(listed.filter(path => path !== 'package.json' && !pkg.files.includes(path)), []);
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort());
    const unpacked = join(tmp, 'unpacked');
    await mkdir(unpacked);
    execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', unpacked]);
    for (const path of listed) {
      const text = await readFile(join(unpacked, 'package', path));
      assert.ok(!text.includes('ricemath-helmholtz-rust'), `packed file ${path} still names ricemath-helmholtz-rust`);
    }
    const app = join(tmp, 'app');
    await mkdir(app);
    await writeFile(join(app, 'package.json'), '{"name": "probe", "private": true, "type": "module"}\n');
    npm(['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);
    // Resolve the bare name from the install folder, through the package "exports" map.
    await writeFile(join(app, 'probe.mjs'), "export * from '@ricemath/helmholtz';\n");
    const wrapper = await import(pathToFileURL(join(app, 'probe.mjs')).href);
    const fromPackage = await wrapper.load();
    const bytes = await readFile(join(app, 'node_modules/@ricemath/helmholtz/helmholtz.wasm'));
    const fromBytes = await wrapper.load(bytes);
    assert.equal(fromPackage.version, fromBytes.version);
    const lines = (await readFile(fixtures, 'utf8')).split('\n').map(line => line.split('\t'));
    const rows = lines.filter(f => f.length === 8 && f[0] === 'R' && f[6] === '0');
    const row = rows.find(f => f[1] === '53');
    assert.ok(row, `no successful f64 fixture row in ${fixtures}`);
    const [, , number, label, args, results] = row;
    for (const m of [fromPackage, fromBytes])
      assert.equal(encode(m.f64.call(m.functionNames[Number(number)], decode(args))), results, label);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
