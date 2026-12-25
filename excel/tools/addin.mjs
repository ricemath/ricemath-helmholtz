import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type.includes("string") ? "any" : "number",
  dimensionality: type.includes("[][]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((p) => p.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*(\(number \| string\)(?:\[\])*|number(?:\[\])*)/g,
    )) {
      const [, raw, , signature, result] = match;
      const doc = raw.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = signature
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, type] = p.trim().split(/\s*:\s*/);
          const text = new RegExp(`@param ${name}([^\\n]*)`).exec(doc)?.[1]?.trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return functions;
}
function functionsJson(check) {
  const functions = metadata();
  const output = `${JSON.stringify({ functions }, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (check) {
    const previous = read(path).split("\n");
    const lines = output.split("\n");
    const index = Array.from({ length: Math.max(previous.length, lines.length) }, (_, i) => i).find(
      (i) => previous[i] !== lines[i],
    );
    if (index !== undefined) {
      const active = [...lines.slice(0, index + 1)]
        .reverse()
        .find((line) => line.includes('"id":'));
      fail(
        `${path}:${index + 1}: ${active ?? "metadata"} differs: expected ${lines[index]}; found ${previous[index]}`,
      );
    }
  } else {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, path), output);
  }
}
// Parse the manifest's XML subset strictly; reject DTDs and undeclared entities.
function xml(text) {
  const stack = [];
  const nodes = [];
  let roots = 0;
  const tokens = text.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== text) fail("Malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?xml ")) continue;
    if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token))
      fail("Invalid XML entity");
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("Text outside XML root");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    const end = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (end) {
      if (stack.pop()?.tag !== end[1]) fail("Mismatched XML element");
      continue;
    }
    const start =
      /^<([A-Za-z_][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*\/?>$/.exec(token);
    if (!start) fail("Malformed XML element");
    const attrs = {};
    for (const attr of start[2].matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)) {
      if (attr[1] in attrs) fail("Duplicate XML attribute");
      attrs[attr[1]] = attr[3];
    }
    const node = { tag: start[1], attrs, text: "" };
    if (!stack.length && ++roots > 1) fail("Multiple XML roots");
    nodes.push(node);
    if (!token.endsWith("/>")) stack.push(node);
  }
  if (stack.length || roots !== 1) fail("Incomplete XML");
  return nodes;
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": null,
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function checkManifest(out) {
  const nodes = xml(read("excel/manifest.xml"));
  const value = (tag) => nodes.find((n) => n.tag === tag)?.text.trim();
  if (!/^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Invalid manifest Id");
  if (value("Version") !== `${JSON.parse(read("excel/package.json")).version}.0`)
    fail("Invalid manifest Version");
  if (
    !nodes.some(
      (n) =>
        n.tag === "bt:String" &&
        n.attrs.id === "Functions.Namespace" &&
        n.attrs.DefaultValue === "HELMHOLTZ",
    )
  )
    fail("Invalid HELMHOLTZ namespace");
  const urls = nodes
    .filter((n) => n.tag === "bt:Url" || n.tag === "SourceLocation")
    .map((n) => n.attrs.DefaultValue)
    .filter((v) => v !== undefined);
  const ids = new Set(nodes.map((n) => n.attrs.id));
  if (nodes.some((n) => n.attrs.resid && !ids.has(n.attrs.resid)))
    fail("Missing manifest resource id");
  for (const url of urls) {
    if (!url.startsWith("https://localhost:3000/")) fail(`Invalid resource URL: ${url}`);
    const path = url.slice("https://localhost:3000/".length);
    if (!(path in assets)) fail(`Missing build resource: ${path}`);
    if (
      out
        ? !existsSync(resolve(out, path))
        : !existsSync(resolve(root, assets[path] ?? path.replace(/\.js$/, ".ts")))
    )
      fail(`Missing manifest file: ${path}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  out = resolve(out);
  functionsJson(true);
  checkManifest();
  execFileSync("tsc", ["-p", "excel/tsconfig.json", "--rootDir", root, "--outDir", out], {
    cwd: root,
    stdio: "inherit",
  });
  const copy = (from, to = from) => {
    mkdirSync(dirname(resolve(out, to)), { recursive: true });
    copyFileSync(resolve(root, from), resolve(out, to));
  };
  for (const path of Object.values(assets).filter(Boolean)) copy(path);
  copy("excel/manifest.xml", "manifest.xml");
  copy("wasm/js/helmholtz.js");
  const wasm = "target/wasm/helmholtz.wasm";
  if (existsSync(resolve(root, wasm))) copy(wasm, "excel/src/helmholtz.wasm");
  else console.log("SKIPPED: helmholtz.wasm is not built");
  checkManifest(out);
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Expected functions-json [--check], check-manifest or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
