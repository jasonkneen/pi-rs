use pi_durable_jsrt::{HostOptions, install};
use pi_jsrt::{JsRuntime, RuntimeOptions};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn perf() {
    let rt = JsRuntime::new(RuntimeOptions { timer_control: true, ..Default::default() }).unwrap();
    let _host = install(&rt, HostOptions::default()).await.unwrap();
    let ns = rt.eval_module(r#"
      import { CodemodeSandbox } from "@earendil-works/pi-codemode";
      import { call } from "pi-durable:bridge";
      export async function run() {
        const t = []; let n = performance.now();
        const lap = (k) => { const m = performance.now(); t.push([k, Math.round(m - n)]); n = m; };
        const s = "x".repeat(6 * 1024 * 1024); lap("repeat");
        const j = JSON.stringify({ v: s }); lap("stringify");
        JSON.parse(j); lap("parse");
        call("codemode.sdk.identifier", "ab"); lap("tiny call");
        try { call("codemode.sdk.parseSource", s); } catch {} lap("6MB arg");
        const sb = new CodemodeSandbox();
        const run = sb.start('return "x".repeat(6 * 1024 * 1024);', { startedAt: 0, seed: 0, onCall() {} });
        const r = await run.result; lap("vm 6MB result");
        return t;
      }
    "#, "/perf.mjs").await.unwrap();
    let out = ns.call_method("run", vec![]).await.unwrap();
    println!("{out}");
    rt.shutdown();
}
