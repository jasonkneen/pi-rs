// The Durable Object class workerd instantiates. All behaviour lives in the Rust
// `Core` (worker/src/lib.rs); this class owns only the Durable Object lifecycle,
// as `TestSession` does in upstream's test-workers/worker.ts.
import { DurableObject } from "cloudflare:workers";
import { Core, initSync } from "./pkg/pi_durable_workerd.js";
// Wrangler's default `CompiledWasm` rule turns this import into a WebAssembly.Module.
import wasm from "./pkg/pi_durable_workerd_bg.wasm";

initSync({ module: wasm });

export { alarmAt, conformanceCases, migrationScenario, runConformanceCase } from "./pkg/pi_durable_workerd.js";

export class TestSession extends DurableObject {
	core;

	constructor(ctx, env) {
		super(ctx, env);
		void ctx.blockConcurrencyWhile(async () => {
			this.core = await Core.open(ctx.storage);
		});
	}

	/** Arm the alarm for a wake, through the Rust alarm host. */
	arm(active, at, now, offset) {
		return this.core.arm(active, at, now, offset);
	}
	armFallback(now) {
		return this.core.armFallback(now);
	}
	async alarm() {}
}

export default {
	fetch: () => new Response("pi-durable workerd test worker"),
};
