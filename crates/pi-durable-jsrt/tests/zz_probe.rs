use pi_durable_jsrt::{HostOptions, install};
use pi_jsrt::{JsRuntime, RuntimeOptions};
#[tokio::test(flavor = "multi_thread")]
async fn probe() {
    let rt = JsRuntime::new(RuntimeOptions { timer_control: true, ..Default::default() }).unwrap();
    install(&rt, HostOptions { vitest: true, ..Default::default() }).await.unwrap();
    let ns = rt.eval_module(r#"
        import { equals } from "vitest";
        export function run() {
            const log = ["x","y","z"]; log.length = 0;
            const name = JSON.parse('"parent"');
            log.push(`run:${name}`); log.push(`resume:${name}`);
            const exp = ["run:parent", "resume:parent"];
            return [equals(log, exp), Object.is(log[0], exp[0]), log[0] === exp[0], Object.keys(log).length, log.length];
        }"#, "/p.mjs").await.unwrap();
    println!("{}", ns.call_method("run", vec![]).await.unwrap());
}
