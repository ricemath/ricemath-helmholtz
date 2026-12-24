// Given wasm/js/README.md and the built wasm module (target/wasm/helmholtz.wasm, or RICEMATH_HELMHOLTZ_WASM),
// when each example block (a js block followed by a text block) runs on a copy of the package, then its output
// equals the text block; each public function has its own section with all seven labels; the sections are in order;
// every link is absolute https or a # link; the page names no old repository.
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

const sections = ['# @ricemath/helmholtz, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Measured inputs', '## Release notes', '## Help', '## Technical notes'];

test('sections are in the order of the row', () => {
  const found = lines.filter(line => /^#{1,2} /.test(line));
  assert.deepEqual(found, sections);
});

test('every link is absolute https or a # link, and no line names the old repository', () => {
  lines.forEach((line, index) => {
    assert.ok(!line.includes(old), `README.md line ${index + 1} names ${old}: ${line}`);
  });
  const targets = [...readme.matchAll(/\]\(([^)]*)\)/g)].map(m => m[1]);
  const bare = [...readme.matchAll(/(?<![(\w])(?:https?|ftp):\/\/[^\s)`]+/g)].map(m => m[0]);
  for (const target of [...targets, ...bare]) {
    assert.ok(target.startsWith('https://') || target.startsWith('#'), `link is not https: ${target}`);
  }
});

test('each public function has its own section with the seven labels in order', async () => {
  const dts = await readFile(join(js, 'helmholtz.d.ts'), 'utf8');
  const body = dts.split('export interface Functions {')[1].split('\n}')[0];
  const names = [...new Set([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]))].filter(n => n !== 'call');
  assert.equal(names.length, 45);
  const labels = ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'];
  for (const name of names) {
    const start = readme.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const end = readme.indexOf('\n#', start + 5);
    const text = readme.slice(start, end);
    let at = 0;
    for (const label of labels) {
      const found = text.indexOf(`- **${label}:**`, at);
      assert.ok(found >= 0, `${name}: label ${label} missing or out of order`);
      at = found;
    }
  }
});

function readFileSyncText(path) {
  return execFileSync('cat', [path], { encoding: 'utf8' });
}

// Collect the examples: a ```js block directly followed by a ```text block.
function examples() {
  const re = /```js\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n([\s\S]*?)\n```/g;
  return [...readme.matchAll(re)].map(m => ({ code: m[1], expected: m[2] }));
}

function preludeBlock() {
  const marker = 'Every example below follows this set-up code.';
  const at = readme.indexOf(marker);
  assert.ok(at >= 0, 'no set-up marker');
  return readme.slice(at).match(/```js\n([\s\S]*?)\n```/)[1];
}

async function runIn(tmp, source) {
  await writeFile(join(tmp, 'example.mjs'), source.replace("'@ricemath/helmholtz'", "'./helmholtz.js'"));
  return execFileSync(process.execPath, [join(tmp, 'example.mjs')], { encoding: 'utf8' }).trimEnd();
}

test('every example runs on the built package and prints the text block after it', async () => {
  const all = examples();
  assert.ok(all.length >= 39, `only ${all.length} examples`);
  const prelude = preludeBlock();
  const tmp = await mkdtemp(join(tmpdir(), 'helmholtz-readme-'));
  try {
    await copyFile(join(js, 'helmholtz.js'), join(tmp, 'helmholtz.js'));
    await copyFile(wasm, join(tmp, 'helmholtz.wasm'));
    await writeFile(join(tmp, 'package.json'), '{"type": "module"}\n');
    for (const { code, expected } of all) {
      const source = code.startsWith('show(') ? `${prelude}\n${code}` : code;
      assert.equal(await runIn(tmp, source), expected, `example output differs for: ${code.split('\n').slice(-2).join(' ')}`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('a README line naming the old repository is found with its line number', () => {
  const hit = ['ok', `see ${old} here`].findIndex(line => line.includes(old));
  assert.equal(hit + 1, 2);
});
