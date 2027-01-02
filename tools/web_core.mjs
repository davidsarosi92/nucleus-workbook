// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

// The browser's core and its files (app/web/workbook.js), tried without a browser:
//
//     node tools/web_core.mjs target/wasm32-wasip1/release/workbook.wasm

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

import { Files, wasi } from "../app/web/workbook.js";

const module = await WebAssembly.compile(await readFile(process.argv[2]));

async function start(files) {
  let x;
  const imports = { wasi_snapshot_preview1: wasi(files, () => x.memory) };
  for (const i of WebAssembly.Module.imports(module)) (imports[i.module] ??= {})[i.name] ??= () => -1;
  x = (await WebAssembly.instantiate(module, imports)).exports;
  x._initialize?.();
  const ask = (command, values = {}) => {
    const request = new TextEncoder().encode(JSON.stringify({ ...values, do: command }));
    const p = x.workbook_room(request.length), out = x.workbook_room(4);
    new Uint8Array(x.memory.buffer).set(request, p);
    const a = x.workbook_call(p, request.length, out), n = new DataView(x.memory.buffer).getUint32(out, true);
    const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer).slice(a, a + n)));
    x.workbook_free(a, n);
    if (answer.error) throw Object.assign(new Error(`${command}: ${answer.error}`), { code: answer.code });
    return answer.ok;
  };
  ask("desk.at", { folder: "/data" });
  return ask;
}

const files = new Files();
for (const f of ["/data", "/files", "/tmp"]) files.folders(f);
const first = await start(files);
const book = first("book.new");
const change = (what) => first("book.change", { book, change: what }).new;
const [sheet] = change({ what: "add_sheet", name: "Goods" });
const [name] = change({ what: "add_column", sheet, name: "Name", kind: "text" });
change({ what: "add_rows", sheet, rows: [{ [name]: "Bolt" }, { [name]: "Nut" }] });
first("book.save", { book, path: "/files/goods.ncwb" });
assert.ok(files.names.get("/files/goods.ncwb").size > 1000, "a file was written");
assert.deepEqual(files.inside("/files"), ["goods.ncwb"], "and nothing beside it");

// Open here, the same file is only read; what is open is not "left".
const twice = first("book.open", { path: "/files/goods.ncwb" });
assert.equal(first("book.describe", { book: twice, language: "en" }).file.read_only, true);
assert.deepEqual(first("desk.left"), []);
first("book.close", { book: twice });

// The page is closed without a word: another one finds what was not saved.
first("book.password", { book, password: "secret" });
const second = await start(files);
assert.equal(second("desk.left").length, 1, "the working copy is there");
second("desk.forget", { left: second("desk.left")[0].id });
const again = second("book.open", { path: "/files/goods.ncwb" });
second("book.password", { book: again, password: "secret" });
second("book.save", { book: again });
second("book.close", { book: again });
assert.throws(() => second("book.open", { path: "/files/goods.ncwb" }), { code: "locked" });
second("book.close", { book: second("book.open", { path: "/files/goods.ncwb", password: "secret" }) });
assert.deepEqual(files.inside("/data/open"), [], "no working copy stays");
console.log("the browser's core works");
