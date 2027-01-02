// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

// The core in a browser's page: WebAssembly, and the files it has there.
//
// The files are in the page's memory, so that the core finds them at once. What
// changed goes to the browser's own storage (IndexedDB) between two requests, in
// one transaction: what is kept is always as it was between two, whenever the
// page is closed. One page has them at a time.
//
// The clock, the console and the way a request is carried over are as in our own
// nucleus v0.5.8, drivers/js/src/wasm.ts.

const PIECE = 65536;
const NAMES = "names", BITS = "bits";
const OK = 0, BADF = 8, EXIST = 20, INVAL = 28, ISDIR = 31, NOENT = 44, NOTDIR = 54, NOTEMPTY = 55, NOTSUP = 58;
const FOLDER = 3, FILE = 4;

class Node {
  constructor(id, folder) {
    this.id = id;
    this.folder = folder;
    this.data = new Uint8Array(0);
    this.size = 0;
    this.at = Date.now();
    this.changed = new Set();
    // The pieces that are in the storage.
    this.kept = 0;
  }

  room(end) {
    if (this.data.length >= end) return;
    const more = new Uint8Array(Math.max(end, Math.min(this.data.length * 2, this.data.length + (64 << 20)), 4096));
    more.set(this.data.subarray(0, this.size));
    this.data = more;
  }

  touch(from, to) {
    for (let i = Math.floor(from / PIECE); i * PIECE < to; i++) this.changed.add(i);
    this.at = Date.now();
  }

  write(bytes, at) {
    const end = at + bytes.length;
    this.room(end);
    if (at > this.size) this.data.fill(0, this.size, at);
    this.data.set(bytes, at);
    this.touch(Math.min(at, this.size), end);
    this.size = Math.max(this.size, end);
  }

  cut(size) {
    this.room(size);
    if (size > this.size) {
      this.data.fill(0, this.size, size);
      this.touch(this.size, size);
    } else if (size % PIECE) {
      this.touch(size - 1, size);
    }
    this.size = size;
    this.at = Date.now();
  }
}

/** Paths are whole, without a slash at their end; "" is the root. */
class Files {
  constructor() {
    this.names = new Map([["", new Node(0, true)]]);
    this.next = 1;
    // Names and nodes that are not in the storage as they are here.
    this.renamed = new Set();
    this.touched = new Set();
    this.gone = [];
  }

  // What is only for now is not kept.
  passing(path) {
    return path === "" || path === "/tmp" || path.startsWith("/tmp/");
  }

  put(path, node) {
    this.names.set(path, node);
    this.renamed.add(path);
  }

  take(path) {
    const node = this.names.get(path);
    this.names.delete(path);
    this.renamed.add(path);
    return node;
  }

  make(path, folder) {
    const node = new Node(this.next++, folder);
    this.put(path, node);
    return node;
  }

  parent(path) {
    return this.names.get(path.slice(0, path.lastIndexOf("/")));
  }

  under(path) {
    const start = path + "/";
    return [...this.names.keys()].filter((p) => p.startsWith(start));
  }

  inside(path) {
    const start = path.length + 1;
    return this.under(path).filter((p) => !p.includes("/", start)).map((p) => p.slice(start)).sort();
  }

  remove(path) {
    this.gone.push(this.take(path));
  }

  rename(from, to) {
    if (from === to) return;
    if (this.names.has(to)) this.remove(to);
    for (const p of [from, ...this.under(from)]) this.put(to + p.slice(from.length), this.take(p));
  }

  folders(path) {
    let at = "";
    for (const part of path.split("/").filter(Boolean)) {
      at += "/" + part;
      if (!this.names.has(at)) this.make(at, true);
    }
  }
}

class Exit extends Error {}

/** WASI preview 1 over `files`, as much of it as the core calls. */
function wasi(files, memory) {
  const view = () => new DataView(memory().buffer);
  const bytes = (p, n) => new Uint8Array(memory().buffer, p, n);
  const text = (p, n) => new TextDecoder().decode(bytes(p, n));
  const open = new Map([[3, { path: "", node: files.names.get(""), at: 0, append: false }]]);
  const lines = { 1: "", 2: "" };
  let next = 4;

  // A path below an open folder; null if it leads out.
  const find = (fd, p, n) => {
    const from = open.get(fd);
    if (!from) return null;
    const parts = from.path.split("/").filter(Boolean);
    for (const part of text(p, n).split("/")) {
      if (part === "" || part === ".") continue;
      if (part === "..") {
        if (!parts.pop()) return null;
      } else parts.push(part);
    }
    return parts.map((x) => "/" + x).join("");
  };
  const stat = (node, out) => {
    const v = view(), ns = BigInt(Math.round(node.at)) * 1000000n;
    bytes(out, 64).fill(0);
    v.setBigUint64(out + 8, BigInt(node.id), true);
    v.setUint8(out + 16, node.folder ? FOLDER : FILE);
    v.setBigUint64(out + 24, 1n, true);
    v.setBigUint64(out + 32, BigInt(node.size), true);
    for (const at of [40, 48, 56]) v.setBigUint64(out + at, ns, true);
    return OK;
  };
  const date = (node, mtime, flags) => {
    if (flags & 4) node.at = Number(mtime / 1000000n);
    if (flags & 8) node.at = Date.now();
    files.touched.add(node);
    return OK;
  };
  const file = (fd) => {
    const f = open.get(fd);
    return f && !f.node.folder ? f : null;
  };
  const read = (f, iovs, n, at, out) => {
    const v = view();
    let all = 0;
    for (let i = 0; i < n; i++) {
      const p = v.getUint32(iovs + 8 * i, true), len = v.getUint32(iovs + 8 * i + 4, true);
      const some = Math.max(0, Math.min(len, f.node.size - at - all));
      bytes(p, some).set(f.node.data.subarray(at + all, at + all + some));
      all += some;
      if (some < len) break;
    }
    v.setUint32(out, all, true);
    return all;
  };
  const write = (f, iovs, n, at, out) => {
    const v = view();
    let all = 0;
    for (let i = 0; i < n; i++) {
      const p = v.getUint32(iovs + 8 * i, true), len = v.getUint32(iovs + 8 * i + 4, true);
      if (len) f.node.write(bytes(p, len), at + all);
      all += len;
    }
    files.touched.add(f.node);
    v.setUint32(out, all, true);
    return all;
  };
  const say = (fd, iovs, n, out) => {
    const v = view();
    let all = 0;
    for (let i = 0; i < n; i++) {
      const len = v.getUint32(iovs + 8 * i + 4, true);
      lines[fd] += text(v.getUint32(iovs + 8 * i, true), len);
      all += len;
    }
    const parts = lines[fd].split("\n");
    lines[fd] = parts.pop();
    for (const line of parts) (fd === 1 ? console.log : console.error)(line);
    v.setUint32(out, all, true);
    return OK;
  };
  const none = (a, b) => {
    view().setUint32(a, 0, true);
    view().setUint32(b, 0, true);
    return OK;
  };

  const calls = {
    args_sizes_get: none,
    args_get: () => OK,
    environ_sizes_get: none,
    environ_get: () => OK,
    clock_res_get: (_, out) => (view().setBigUint64(out, 1000000n, true), OK),
    clock_time_get: (id, _, out) => {
      const ms = id === 0 ? Date.now() : performance.now();
      view().setBigUint64(out, BigInt(Math.round(ms * 1e6)), true);
      return OK;
    },
    random_get: (p, n) => {
      for (let at = 0; at < n; at += 65536) crypto.getRandomValues(bytes(p + at, Math.min(65536, n - at)));
      return OK;
    },
    sched_yield: () => OK,
    proc_exit: (code) => {
      throw new Exit(`the core ended (${code})`);
    },
    // A sleep, which the one thread there is does not do.
    poll_oneoff: (subs, events, n, out) => {
      const v = view();
      for (let i = 0; i < n; i++) {
        bytes(events + 32 * i, 32).fill(0);
        v.setBigUint64(events + 32 * i, v.getBigUint64(subs + 48 * i, true), true);
        v.setUint8(events + 32 * i + 10, v.getUint8(subs + 48 * i + 8));
      }
      v.setUint32(out, n, true);
      return OK;
    },

    fd_prestat_get: (fd, out) => {
      if (fd !== 3) return BADF;
      view().setUint32(out, 0, true);
      view().setUint32(out + 4, 1, true);
      return OK;
    },
    fd_prestat_dir_name: (fd, p, n) => {
      if (fd !== 3 || n < 1) return BADF;
      bytes(p, 1)[0] = 47;
      return OK;
    },
    fd_fdstat_get: (fd, out) => {
      const f = open.get(fd);
      if (!f && (fd < 0 || fd > 2)) return BADF;
      bytes(out, 24).fill(0);
      view().setUint8(out, !f ? 2 : f.node.folder ? FOLDER : FILE);
      view().setUint16(out + 2, f?.append ? 1 : 0, true);
      bytes(out + 8, 16).fill(255);
      return OK;
    },
    fd_fdstat_set_flags: (fd, flags) => {
      const f = open.get(fd);
      if (!f) return BADF;
      f.append = (flags & 1) !== 0;
      return OK;
    },
    fd_filestat_get: (fd, out) => (open.has(fd) ? stat(open.get(fd).node, out) : BADF),
    fd_filestat_set_size: (fd, size) => {
      const f = file(fd);
      if (!f) return BADF;
      f.node.cut(Number(size));
      files.touched.add(f.node);
      return OK;
    },
    fd_filestat_set_times: (fd, _, mtime, flags) => (open.has(fd) ? date(open.get(fd).node, mtime, flags) : BADF),
    fd_close: (fd) => (open.delete(fd) ? OK : BADF),
    fd_sync: (fd) => (open.has(fd) ? OK : BADF),
    fd_datasync: (fd) => (open.has(fd) ? OK : BADF),
    fd_advise: () => OK,
    fd_allocate: () => NOTSUP,
    fd_read: (fd, iovs, n, out) => {
      const f = file(fd);
      if (!f) return BADF;
      f.at += read(f, iovs, n, f.at, out);
      return OK;
    },
    fd_pread: (fd, iovs, n, at, out) => {
      const f = file(fd);
      if (!f) return BADF;
      read(f, iovs, n, Number(at), out);
      return OK;
    },
    fd_write: (fd, iovs, n, out) => {
      if (fd === 1 || fd === 2) return say(fd, iovs, n, out);
      const f = file(fd);
      if (!f) return BADF;
      if (f.append) f.at = f.node.size;
      f.at += write(f, iovs, n, f.at, out);
      return OK;
    },
    fd_pwrite: (fd, iovs, n, at, out) => {
      const f = file(fd);
      if (!f) return BADF;
      write(f, iovs, n, Number(at), out);
      return OK;
    },
    fd_seek: (fd, by, whence, out) => {
      const f = file(fd);
      if (!f) return BADF;
      const to = Number(by) + (whence === 0 ? 0 : whence === 1 ? f.at : f.node.size);
      if (to < 0) return INVAL;
      f.at = to;
      view().setBigUint64(out, BigInt(to), true);
      return OK;
    },
    fd_tell: (fd, out) => {
      const f = file(fd);
      if (!f) return BADF;
      view().setBigUint64(out, BigInt(f.at), true);
      return OK;
    },
    fd_readdir: (fd, p, n, cookie, out) => {
      const f = open.get(fd);
      if (!f || !f.node.folder) return BADF;
      // The list as it was when it was begun: one is deleted while it is read.
      if (cookie === 0n || !f.list) {
        f.list = files.inside(f.path).map((name) => [name, files.names.get(f.path + "/" + name)]);
      }
      let at = 0;
      for (let i = Number(cookie); i < f.list.length && at < n; i++) {
        const name = new TextEncoder().encode(f.list[i][0]), entry = new Uint8Array(24 + name.length);
        const v = new DataView(entry.buffer);
        v.setBigUint64(0, BigInt(i + 1), true);
        v.setBigUint64(8, BigInt(f.list[i][1].id), true);
        v.setUint32(16, name.length, true);
        v.setUint8(20, f.list[i][1].folder ? FOLDER : FILE);
        entry.set(name, 24);
        const some = entry.subarray(0, n - at);
        bytes(p + at, some.length).set(some);
        at += some.length;
      }
      view().setUint32(out, at, true);
      return OK;
    },

    path_open: (fd, _, p, n, how, rights, inheriting, flags, out) => {
      const path = find(fd, p, n);
      if (path === null) return NOENT;
      const [create, folder, only, empty] = [1, 2, 4, 8].map((bit) => (how & bit) !== 0);
      let node = files.names.get(path);
      if (node && create && only) return EXIST;
      if (!node) {
        if (!create) return NOENT;
        const parent = files.parent(path);
        if (!parent) return NOENT;
        if (!parent.folder) return NOTDIR;
        node = files.make(path, false);
      }
      if (folder && !node.folder) return NOTDIR;
      if (node.folder && (create || empty)) return ISDIR;
      if (empty) {
        node.cut(0);
        files.touched.add(node);
      }
      open.set(next, { path, node, at: 0, append: (flags & 1) !== 0 });
      view().setUint32(out, next++, true);
      return OK;
    },
    path_filestat_get: (fd, _, p, n, out) => {
      const node = files.names.get(find(fd, p, n));
      return node ? stat(node, out) : NOENT;
    },
    path_filestat_set_times: (fd, _, p, n, __, mtime, flags) => {
      const node = files.names.get(find(fd, p, n));
      return node ? date(node, mtime, flags) : NOENT;
    },
    path_create_directory: (fd, p, n) => {
      const path = find(fd, p, n);
      if (path === null) return NOENT;
      if (files.names.has(path)) return EXIST;
      if (!files.parent(path)) return NOENT;
      files.make(path, true);
      return OK;
    },
    path_remove_directory: (fd, p, n) => {
      const path = find(fd, p, n), node = files.names.get(path);
      if (!node || path === "") return NOENT;
      if (!node.folder) return NOTDIR;
      if (files.inside(path).length) return NOTEMPTY;
      files.remove(path);
      return OK;
    },
    path_unlink_file: (fd, p, n) => {
      const path = find(fd, p, n), node = files.names.get(path);
      if (!node) return NOENT;
      if (node.folder) return ISDIR;
      files.remove(path);
      return OK;
    },
    path_rename: (fd, p, n, into, q, m) => {
      const from = find(fd, p, n), to = find(into, q, m), node = files.names.get(from), there = files.names.get(to);
      if (!node || to === null || !files.parent(to)) return NOENT;
      if (to.startsWith(from + "/")) return INVAL;
      if (there && from !== to) {
        if (there.folder && !node.folder) return ISDIR;
        if (!there.folder && node.folder) return NOTDIR;
        if (there.folder && files.inside(to).length) return NOTEMPTY;
      }
      files.rename(from, to);
      return OK;
    },
  };
  // What is not there says so.
  return new Proxy(calls, { get: (all, name) => all[name] ?? (() => NOTSUP) });
}

const done = (request) =>
  new Promise((yes, no) => {
    request.onsuccess = () => yes(request.result);
    request.onerror = () => no(request.error);
  });

const ended = (t) =>
  new Promise((yes, no) => {
    t.oncomplete = () => yes();
    t.onabort = t.onerror = () => no(t.error ?? new Error("the browser's storage failed"));
  });

/** The browser's storage. */
class Store {
  static async open(name) {
    const request = indexedDB.open(name, 1);
    request.onupgradeneeded = () => {
      request.result.createObjectStore(NAMES);
      request.result.createObjectStore(BITS);
    };
    const s = new Store();
    s.db = await done(request);
    return s;
  }

  async load(files) {
    const t = this.db.transaction([NAMES, BITS]), names = t.objectStore(NAMES), bits = t.objectStore(BITS);
    const [paths, all] = await Promise.all([done(names.getAllKeys()), done(names.getAll())]);
    await Promise.all(
      all.map(async ({ id, folder, size, at }, i) => {
        const node = new Node(id, folder);
        files.names.set(paths[i], node);
        files.next = Math.max(files.next, id + 1);
        if (!folder && size > 0) {
          node.room(size);
          const range = IDBKeyRange.bound([id, 0], [id, Infinity]);
          const [keys, pieces] = await Promise.all([done(bits.getAllKeys(range)), done(bits.getAll(range))]);
          keys.forEach(([, n], j) => {
            const from = n * PIECE;
            if (from < size) node.data.set(pieces[j].subarray(0, size - from), from);
          });
        }
        node.size = size;
        node.at = at;
        node.kept = Math.ceil(size / PIECE);
      }),
    );
  }

  /** What changed in `files`, all of it or nothing. */
  async keep(files) {
    const { renamed, touched, gone } = files;
    if (!renamed.size && !touched.size && !gone.length) return;
    files.renamed = new Set();
    files.touched = new Set();
    files.gone = [];
    const t = this.db.transaction([NAMES, BITS], "readwrite");
    const names = t.objectStore(NAMES), bits = t.objectStore(BITS), undo = [];
    for (const [path, node] of files.names) {
      if (files.passing(path) || !(renamed.has(path) || touched.has(node))) continue;
      const { id, folder, size, at } = node, pieces = Math.ceil(size / PIECE), had = node.kept, changed = node.changed;
      names.put({ id, folder, size, at }, path);
      // One that came from where nothing is kept was never written.
      for (const n of changed) {
        if (n < pieces) bits.put(node.data.slice(n * PIECE, Math.min(size, (n + 1) * PIECE)), [id, n]);
      }
      if (pieces < had) bits.delete(IDBKeyRange.bound([id, pieces], [id, Infinity]));
      node.changed = new Set();
      node.kept = pieces;
      undo.push(() => {
        node.kept = Math.max(had, node.kept);
        changed.forEach((n) => node.changed.add(n));
      });
    }
    for (const path of renamed) if (!files.names.has(path)) names.delete(path);
    for (const { id, kept } of gone) if (kept) bits.delete(IDBKeyRange.bound([id, 0], [id, Infinity]));
    try {
      await ended(t);
    } catch (e) {
      // It is tried again with the next change.
      undo.forEach((f) => f());
      renamed.forEach((p) => files.renamed.add(p));
      touched.forEach((n) => files.touched.add(n));
      files.gone.push(...gone);
      throw e;
    }
  }
}

/** Holds the files for this page; false if another page has them. */
function alone(name) {
  return new Promise((answer, fail) => {
    navigator.locks
      .request(name, { ifAvailable: true }, (lock) => {
        answer(lock !== null);
        return lock && new Promise(() => {});
      })
      .catch(fail);
  });
}

class Core {
  constructor() {
    this.files = new Files();
    this.keeping = Promise.resolve();
    this.timer = null;
    this.dead = null;
    /** Told of a failure to keep what changed, and with null that it went well again. */
    this.onkept = null;
    this.failed = false;
  }

  /** "busy": another page has the files. */
  async begin(name, source) {
    if (!(await alone(name))) return "busy";
    const [module, store] = await Promise.all([
      WebAssembly.compileStreaming(fetch(source)).catch(async () =>
        WebAssembly.compile(await (await fetch(source)).arrayBuffer()),
      ),
      Store.open(name),
    ]);
    this.store = store;
    await store.load(this.files);
    for (const folder of ["/data", "/files", "/tmp"]) this.files.folders(folder);
    const imports = { wasi_snapshot_preview1: wasi(this.files, () => this.x.memory) };
    // The embedded edition's own storage, which the workbook does not use.
    for (const i of WebAssembly.Module.imports(module)) (imports[i.module] ??= {})[i.name] ??= () => -1;
    const instance = await WebAssembly.instantiate(module, imports);
    this.x = instance.exports;
    this.x._initialize?.();
    addEventListener("visibilitychange", () => document.visibilityState === "hidden" && this.keep());
    addEventListener("pagehide", () => this.keep());
    // Not evicted when the disk is full, if the browser agrees.
    navigator.storage?.persist?.().catch(() => {});
    return "ready";
  }

  /** A request's bytes; the answer's. */
  call(request) {
    if (this.dead) throw this.dead;
    const x = this.x;
    try {
      const p = x.workbook_room(request.length), out = x.workbook_room(4);
      new Uint8Array(x.memory.buffer).set(request, p);
      const a = x.workbook_call(p, request.length, out);
      const n = new DataView(x.memory.buffer).getUint32(out, true);
      const answer = new Uint8Array(x.memory.buffer).slice(a, a + n);
      x.workbook_free(a, n);
      x.workbook_free(p, request.length);
      x.workbook_free(out, 4);
      this.soon();
      return answer;
    } catch (e) {
      // Stopped midway: what it left is not kept, and the page begins again
      // from what was before.
      this.dead = e instanceof Error ? e : new Error(String(e));
      clearTimeout(this.timer);
      throw this.dead;
    }
  }

  soon() {
    this.timer ??= setTimeout(() => this.keep(), 150);
  }

  /** Keeps what changed; done when it is kept. */
  keep() {
    clearTimeout(this.timer);
    this.timer = null;
    if (this.dead || !this.store) return this.keeping;
    this.keeping = this.keeping
      .then(() => (this.dead ? undefined : this.store.keep(this.files)))
      .then(
        () => {
          if (this.failed) this.onkept?.(null);
          this.failed = false;
        },
        (e) => {
          this.failed = true;
          this.onkept?.(String(e?.message ?? e));
        },
      );
    return this.keeping;
  }

  list(folder) {
    return this.files.inside(folder).filter((n) => !this.files.names.get(folder + "/" + n).folder);
  }

  changed(path) {
    return this.files.names.get(path)?.at ?? 0;
  }

  exists(path) {
    return this.files.names.has(path);
  }

  read(path) {
    const node = this.files.names.get(path);
    return node && !node.folder ? node.data.slice(0, node.size) : null;
  }

  write(path, bytes) {
    this.files.folders(path.slice(0, path.lastIndexOf("/")));
    const node = this.files.names.get(path) ?? this.files.make(path, false);
    node.cut(0);
    node.write(bytes, 0);
    this.files.touched.add(node);
    this.soon();
  }

  remove(path) {
    if (this.files.names.has(path)) this.files.remove(path);
    this.soon();
  }

  /** Hands a file to the user. */
  give(path, name) {
    const at = URL.createObjectURL(new Blob([this.read(path)], { type: "application/octet-stream" }));
    const a = Object.assign(document.createElement("a"), { href: at, download: name });
    a.click();
    setTimeout(() => URL.revokeObjectURL(at), 60000);
  }

  /** Shows a PDF in a tab of its own, whose reader prints it. */
  show(path) {
    const at = URL.createObjectURL(new Blob([this.read(path)], { type: "application/pdf" }));
    if (!window.open(at, "_blank")) this.give(path, path.slice(path.lastIndexOf("/") + 1));
    setTimeout(() => URL.revokeObjectURL(at), 600000);
  }
}

globalThis.workbookCore = new Core();
export { Core, Files, Store, wasi };
