### Host-ack step barrier

Two stock retention cases ("holds an owner for work its own terminal commit creates…", "aborts work created in a forgotten conversation…") failed under load: native work the scheduler started (a task's first step, an abort handler's start) overtook the JS caller's continuation. Upstream's microtask order runs that continuation before the step, so the native order let a task run with stale input or after its cancelling owner had ended.

Fix: an optional `StepGate(TaskId)` on `SchedulerOptions`/`HarnessOptions`, awaited before each step. Reservation and abort marking stay ungated, keeping the order tree → reserve → continuation → step. The bridge counts frames written; the host acks them once its microtask queue drains (setImmediate after a leading `host.acks` offer in the process transport; a posted runtime task, `transport.ackLater`, in the embedded one so fake timers can't see it). A step waits until every earlier frame is acked. Only a synchronous phase.turn opens the gate, and only for its own task. Regression: `tests/scheduler_step_gate.rs`.

Results: 80-loader stress 0/40 for both cases on the process bridge (was 4/40 and 8/25); embedded 0/32 (was 7/16). All 38 stock task suites (597 cases per mode), sqlite 105/105 per mode, 8 session suites, codemode-declarations, and all 42 embedded harness/codemode files (1482 cases, both modes) pass. Cost: ~5% on step-heavy cases under heavy load.

Open: at load ≥200, "forgets ended subagent chains" occasionally exceeds 5s (2/40 in one batch); the embedded 20,000-deep retention case times out at 60s at load ≥200 with or without the gate (passes at load ~25) — embedded per-task overhead is higher than the process bridge.
