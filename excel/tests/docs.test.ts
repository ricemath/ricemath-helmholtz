import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";

const run = promisify(execFile);
const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM is required");
const doc = await readFile("docs/excel.md", "utf8");
const docLines = doc.split("\n");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** Return the lines of the first fenced block with the given language at or after a line index. */
function block(language: string, from: number): { lines: string[]; start: number } {
  const open = docLines.findIndex((line, index) => index >= from && line === `\`\`\`${language}`);
  assert.ok(open >= 0, `no ${language} block after line ${String(from + 1)}`);
  const close = docLines.findIndex((line, index) => index > open && line === "```");
  assert.ok(close > open, `the ${language} block is not closed`);
  return { lines: docLines.slice(open + 1, close), start: open + 2 };
}

await test("Given the example and the module, when run, then each output line equals the document", async (): Promise<void> => {
  const at = docLines.indexOf(marker);
  assert.ok(at >= 0, "the expected-output marker is missing from docs/excel.md");
  const expected = block("text", at);
  assert.equal(docLines[at + 1], "```text", "the text block must follow the marker line");
  const { stdout } = await run(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasmPath],
    { encoding: "utf8" },
  );
  const actual = stdout.replace(/\n$/, "").split("\n");
  const count = Math.max(actual.length, expected.lines.length);
  for (let index = 0; index < count; index += 1) {
    assert.equal(
      actual[index],
      expected.lines[index],
      `docs/excel.md line ${String(expected.start + index)} differs from the example output:\n${actual.join("\n")}`,
    );
  }
});

await test("Given the document, when its ts block is read, then it equals the example source", async (): Promise<void> => {
  const source = await readFile("excel/examples/example.ts", "utf8");
  const shown = block("ts", 0);
  assert.equal(
    `${shown.lines.join("\n")}\n`,
    source,
    `the ts block at docs/excel.md line ${String(shown.start)} differs from excel/examples/example.ts`,
  );
});

await test("Given functions.json, when the document is read, then it names every id", async (): Promise<void> => {
  const json = JSON.parse(await readFile("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`HELMHOLTZ.${id}\``), `docs/excel.md does not name HELMHOLTZ.${id}`);
  }
});

await test("Given the document, when read, then it has no TODO and marks the hand steps", (): void => {
  assert.ok(!doc.includes("TODO"), "docs/excel.md contains TODO");
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(docLines.includes(`## ${heading}`), `missing section ${heading}`);
  }
  assert.ok(
    doc.includes("by hand on your computer"),
    "the sideload steps must be marked as hand steps",
  );
});

await test("Given the function sections, when an Example shows a printed cell, then the Quick start output holds it", (): void => {
  const at = docLines.indexOf(marker);
  const expected = block("text", at).lines;
  let shown = 0;
  for (const line of docLines) {
    if (!line.startsWith("- **Example:**")) continue;
    for (const match of line.matchAll(/`(=HELMHOLTZ\.[^`]*\))` shows `([^`]*)`/g)) {
      shown += 1;
      const cell = match[1] ?? "";
      const value = match[2] ?? "";
      assert.ok(
        expected.some((out) => out.startsWith(cell) && out.endsWith(value)),
        `${cell} ${value} is not in the Quick start output`,
      );
    }
  }
  assert.ok(shown >= 5, "the function sections must show the example cells");
});
