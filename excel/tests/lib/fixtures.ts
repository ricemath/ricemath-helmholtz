import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function decode(bits: string): number[] {
  if (bits === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return bits.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`), true);
    return view.getFloat64(0, true);
  });
}

export function encode(values: number[]): string {
  const view = new DataView(new ArrayBuffer(8));
  return values.length === 0
    ? "-"
    : values
        .map((value): string => {
          view.setFloat64(0, value, true);
          return view.getBigUint64(0, true).toString(16).padStart(16, "0");
        })
        .join(",");
}

export async function readTable(table: string): Promise<string[][]> {
  assert.match(table, /^(fixtures|data)\/[a-z_0-9]+$/);
  const text = await readFile(new URL(`../../../tests/${table}.tsv`, import.meta.url), "utf8");
  return text
    .split(/\r?\n/)
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .slice(1)
    .map((line): string[] => line.split("\t"));
}

type Row = Readonly<{
  functionId: number;
  label: string;
  table: string;
  line: number;
  args: number[];
  bits: string;
  status: number;
  field: string;
}>;

export async function readResults(path: string): Promise<Row[]> {
  const text = await readFile(path, "utf8");
  const rows: Row[] = [];
  let count = 0;
  let end: number | undefined;
  for (const line of text.trimEnd().split(/\r?\n/)) {
    assert.equal(end, undefined, "line after END");
    if (line.startsWith("END ")) {
      assert.match(line, /^END [0-9]+$/);
      end = Number(line.slice(4));
      continue;
    }
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    const [tag, precision, id, label, args, bits, status, field] = fields;
    assert.equal(tag, "R");
    assert.ok(precision === "53" || precision === "24");
    count++;
    if (precision === "24") continue;
    assert.ok(id && label && args && bits && status && field);
    const [table, position] = label.split(":");
    assert.ok(table && position);
    assert.match(id, /^\d+$/);
    assert.match(position, /^[1-9]\d*$/);
    assert.match(status, /^\d+$/);
    decode(bits);
    rows.push({
      functionId: Number(id),
      label,
      table,
      line: Number(position),
      args: decode(args),
      bits,
      status: Number(status),
      field,
    });
  }
  assert.equal(count, end, "END count differs or is missing");
  assert.ok(rows.length > 0, "no f64 result rows");
  return rows;
}
