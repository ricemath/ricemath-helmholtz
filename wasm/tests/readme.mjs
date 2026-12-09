// Given wasm/js/README.md and the built wasm module (target/wasm/helmholtz.wasm, or RICEMATH_HELMHOLTZ_WASM),
// when the first "Example (Node)" code block runs on a copy of the package, then its output equals the expected
// output in the "// ..." comments; the sections are in order; every link is absolute https; no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs, after the WebAssembly build step of tools/gate.sh.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFile, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const wasm = process.env.RICEMATH_HELMHOLTZ_WASM || join(root, 'target/wasm/helmholtz.wasm');
const readme = await readFile(join(js, 'README.md'), 'utf8');
const lines = readme.split('\n');
const old = 'ricemath-helmholtz-rust';

const sections = ['# @ricemath/helmholtz', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

test('sections are in the order of the row', () => {
  const found = lines.filter(line => /^#{1,2} /.test(line));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names the old repository', () => {
  lines.forEach((line, index) => {
    assert.ok(!line.includes(old), `README.md line ${index + 1} names ${old}: ${line}`);
  });
  const targets = [...readme.matchAll(/\]\(([^)]*)\)/g)].map(m => m[1]);
  const bare = [...readme.matchAll(/(?<![(\w])(?:https?|ftp):\/\/[^\s)`]+/g)].map(m => m[0]);
  for (const target of [...targets, ...bare]) assert.ok(target.startsWith('https://'), `link is not https: ${target}`);
  assert.ok(bare.includes('https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/wasm.md'));
});

test('first Node example runs on the built package and prints the commented output', async () => {
  const start = readme.indexOf('## Example (Node)');
  const block = readme.slice(start).match(/```js\n([\s\S]*?)\n```/)?.[1];
  assert.ok(block, 'no js block in Example (Node)');
  const expected = block.split('\n').flatMap(line => {
    const m = line.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
    return m ? [m[1]] : [];
  });
  assert.ok(expected.length >= 2, 'example has fewer than two expected output comments');
  const tmp = await mkdtemp(join(tmpdir(), 'helmholtz-readme-'));
  try {
    await copyFile(join(js, 'helmholtz.js'), join(tmp, 'helmholtz.js'));
    await copyFile(wasm, join(tmp, 'helmholtz.wasm'));
    await writeFile(join(tmp, 'package.json'), '{"type": "module"}\n');
    await writeFile(join(tmp, 'example.mjs'), block.replace("'@ricemath/helmholtz'", "'./helmholtz.js'"));
    const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('a README line naming the old repository is found with its line number', () => {
  const hit = ['ok', `see ${old} here`].findIndex(line => line.includes(old));
  assert.equal(hit + 1, 2);
});
