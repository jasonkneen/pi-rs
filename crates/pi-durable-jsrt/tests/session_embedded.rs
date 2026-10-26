//! Chunk C: the embedded Session kernel, MemoryStorage and the storage backends whose drivers are
//! JS objects (`storage.*`).

use pi_durable_jsrt::{HostOptions, install};
use pi_jsrt::{JsRuntime, RuntimeOptions};
use serde_json::json;

async fn runtime() -> JsRuntime {
    let rt = JsRuntime::new(RuntimeOptions {
        timer_control: true,
        ..Default::default()
    })
    .unwrap();
    install(&rt, HostOptions::default()).await.unwrap();
    rt
}

async fn run(rt: &JsRuntime, src: &str) -> serde_json::Value {
    let ns = rt
        .eval_module(src, "/session-embedded-test.mjs")
        .await
        .unwrap();
    ns.call_method("run", vec![]).await.unwrap()
}

/// A minimal upstream-shaped `SqliteDatabase` over `node:sqlite`, with a settlement hook.
const DRIVER: &str = r#"
import { DatabaseSync } from "node:sqlite";
class Executor {
  constructor(db) { this.db = db; }
  async exec(sql) { this.db.exec(sql); }
  async run(sql, ...params) { this.db.prepare(sql).run(...params); }
  async get(sql, ...params) { return this.db.prepare(sql).get(...params); }
  async all(sql, ...params) { return this.db.prepare(sql).all(...params); }
}
export class Driver extends Executor {
  calls = 0;
  constructor() { super(new DatabaseSync(":memory:")); }
  async transaction(callback) {
    this.calls++;
    this.db.exec("BEGIN IMMEDIATE");
    try {
      const value = await callback(new Executor(this.db));
      this.db.exec("COMMIT");
      return value;
    } catch (error) {
      this.db.exec("ROLLBACK");
      throw error;
    }
  }
  async close() { this.db.close(); }
}
"#;

#[tokio::test(flavor = "multi_thread")]
async fn sqlite_storage_runs_over_a_js_driver() {
    let rt = runtime().await;
    let out = run(
        &rt,
        &format!(
            r#"{DRIVER}
        import {{ SqliteStorage, CURRENT_SQLITE_SCHEMA_VERSION, SQLITE_MIGRATIONS, applySqliteMigrations }} from "@earendil-works/pi-durable/storage/sqlite";
        const context = {{ abortSignal: undefined, value() {{ return undefined; }} }};
        export async function run() {{
            const driver = new Driver();
            const storage = await SqliteStorage.open(driver);
            const adopted = [];
            const seq = await storage.commit([{{ type: "conversation", value: {{ id: 1 }} }}, {{ type: "entry", value: {{ id: 2, conversationId: 1, kind: "note", data: "\ud800" }} }}], (s) => adopted.push(s), context);
            const entry = await storage.entry(2, context);
            const scan = await storage.scanEntries({{ conversationId: 1 }}, 10, undefined, context);
            let duplicate;
            try {{ await storage.commit([{{ type: "conversation", value: {{ id: 1 }} }}], () => {{}}, context); }} catch (e) {{ duplicate = e.message; }}
            const failure = new Error("adopt failed");
            let thrown;
            try {{ await storage.commit([{{ type: "entry", value: {{ id: 3, conversationId: 1, kind: "x" }} }}], () => {{ throw failure; }}, context); }} catch (e) {{ thrown = e === failure; }}
            const closing = storage.close(context);
            const same = storage.close(context) === closing;
            await closing;
            let closed;
            try {{ await storage.mintId(); }} catch (e) {{ closed = e.message; }}
            const migrated = new Driver();
            await applySqliteMigrations(migrated, SQLITE_MIGRATIONS.slice(0, 1));
            const version = (await migrated.get("SELECT version FROM durable_schema WHERE singleton = 1")).version;
            return {{ seq, adopted, kind: entry.entry.kind, lone: entry.entry.data.charCodeAt(0), items: scan.items.length, duplicate: typeof duplicate, thrown, same, closed, transactions: driver.calls > 0, current: CURRENT_SQLITE_SCHEMA_VERSION, version }};
        }}
        "#
        ),
    )
    .await;
    assert_eq!(
        out,
        json!({
            "seq": 1, "adopted": [1], "kind": "note", "lone": 0xd800, "items": 1, "duplicate": "string",
            "thrown": true, "same": true, "closed": "SqliteStorage is closed", "transactions": true,
            "current": 2, "version": 1
        })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn jsonl_storage_runs_over_a_js_filesystem() {
    let dir = tempfile::tempdir().unwrap();
    let rt = runtime().await;
    let src = r#"
        import * as fs from "node:fs/promises";
        import * as path from "node:path";
        import { JsonlStorage } from "@earendil-works/pi-durable/storage/jsonl";
        const context = { abortSignal: undefined, value() { return undefined; } };
        const ok = (value) => ({ ok: true, value });
        const fail = (e, p) => ({ ok: false, error: { code: e.code === "ENOENT" ? "not_found" : "unknown", message: e.message, path: p } });
        const wrap = (p, f) => f().then(ok, (e) => fail(e, p));
        class Fs {
          id = "test"; cwd = DIR; calls = 0;
          absolutePath(p) { this.calls++; return Promise.resolve(ok(path.resolve(this.cwd, p))); }
          joinPath(parts) { return Promise.resolve(ok(path.join(...parts))); }
          readBinaryFile(p) { this.calls++; return wrap(p, async () => new Uint8Array(await fs.readFile(p))); }
          writeFile(p, c) { this.calls++; return wrap(p, () => fs.writeFile(p, c)); }
          appendFile(p, c) { this.calls++; return wrap(p, () => fs.appendFile(p, c)); }
          truncateFile(p, n) { return wrap(p, () => fs.truncate(p, n)); }
          flushFile(p) { return Promise.resolve(ok(undefined)); }
          renameFile(a, b) { return wrap(a, () => fs.rename(a, b)); }
          listDir(p) { return wrap(p, async () => (await fs.readdir(p, { withFileTypes: true })).map((d) => ({ name: d.name, path: path.join(p, d.name), kind: d.isDirectory() ? "directory" : "file", size: 0, mtimeMs: 0 }))); }
          createDir(p, o) { return wrap(p, () => fs.mkdir(p, o)); }
          remove(p, o) { return wrap(p, () => fs.rm(p, o)); }
        }
        export async function run() {
          const files = new Fs();
          const storage = await JsonlStorage.open(path.join(DIR, "store"), files, context);
          const seq = await storage.commit([{ type: "conversation", value: { id: 1 } }], () => {}, context);
          await storage.close(context);
          const reopened = await JsonlStorage.open(path.join(DIR, "store"), files, context);
          const conversation = await reopened.conversation(1, context);
          await reopened.close(context);
          return { seq, conversation, used: files.calls > 0 };
        }
    "#
    .replace("DIR", &format!("{:?}", dir.path().to_string_lossy()));
    let out = run(&rt, &src).await;
    assert_eq!(
        out,
        json!({ "seq": 1, "conversation": { "id": 1 }, "used": true })
    );
}
