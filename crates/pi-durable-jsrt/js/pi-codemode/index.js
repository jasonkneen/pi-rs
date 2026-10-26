// @earendil-works/pi-codemode over the native pi-codemode crate (src/dispatch/codemode.rs and
// codemode/sdk.rs, `codemode.sdk.*`). Upstream runs QuickJS compiled to wasm in a worker; Boa has
// neither, so the VM is pi-codemode's Boa VM on its own thread. `start` (the deterministic,
// caller-answered run durable code mode uses) is native; `execute` with live tools, the inline
// and remote sandboxes and loading QuickJS are not embedded and throw.

import { call, callAsync } from "pi-durable:bridge";

export {
  DEFAULT_INPUT_SCHEMA_MAX_CHARS,
  renderDeclarations,
  renderToolOutputType,
  renderToolSample,
  renderToolSignature,
  schemaToType,
  toCodemodeIdentifier,
} from "@earendil-works/pi-codemode/declarations";
export {
  CODEMODE_OPTIONS_PREFIX,
  CODEMODE_SOURCE_GRAMMAR,
  CodemodeSourceError,
  parseCodemodeSource,
} from "@earendil-works/pi-codemode/source";

import { toCodemodeIdentifier } from "@earendil-works/pi-codemode/declarations";

const constants = call("codemode.sdk.constants");

export const MAX_OUTPUT_CHARS = constants.MAX_OUTPUT_CHARS;
export const MAX_OUTPUT_ITEMS = constants.MAX_OUTPUT_ITEMS;
export const MAX_STORE_TOTAL_CHARS = constants.MAX_STORE_TOTAL_CHARS;
export const MAX_STORE_VALUE_CHARS = constants.MAX_STORE_VALUE_CHARS;
export const DEFAULT_INTERRUPT_BUDGET = constants.DEFAULT_INTERRUPT_BUDGET;

function notEmbedded(what) {
  return new Error(`not embedded: ${what} needs QuickJS (wasm), which pi-jsrt does not run`);
}

function abortMessage(signal) {
  const reason = signal?.reason;
  return reason instanceof Error ? reason.message : undefined;
}

/** Tool table, defaults and in-flight runs; every embedded sandbox runs pi-codemode's Boa VM. */
export class CodemodeSandboxBase {
  #toolsByName = new Map();
  #globalsByName = new Map();
  #native;
  #closed = false;

  constructor(options = {}) {
    this.#native = call("codemode.sdk.sandboxNew", {
      timeoutMs: options.timeoutMs,
      memoryLimitBytes: options.memoryLimitBytes,
      interruptBudget: options.interruptBudget,
    });
    for (const tool of options.tools ?? []) this.registerTool(tool);
    for (const global of options.globals ?? []) this.#globalsByName.set(global.name, global);
  }

  /** Throws if a tool with the same name is already registered. */
  registerTool(tool) {
    if (this.#toolsByName.has(tool.name)) throw new Error(`Tool "${tool.name}" is already registered`);
    this.#toolsByName.set(tool.name, tool);
  }

  unregisterTool(name) {
    return this.#toolsByName.delete(name);
  }

  get tools() {
    return [...this.#toolsByName.values()];
  }

  get globals() {
    return [...this.#globalsByName.values()];
  }

  execute(_code, _options = {}) {
    if (this.#closed) return Promise.reject(new Error("Sandbox is closed"));
    return Promise.reject(notEmbedded("CodemodeSandbox.execute"));
  }

  /** Run `code` deterministically, with the caller answering its calls through `options.onCall`. */
  start(code, options) {
    if (this.#closed) throw new Error("Sandbox is closed");
    if (!Number.isFinite(options.startedAt) || options.startedAt < 0) {
      throw new Error("startedAt must be a non-negative number of milliseconds since the epoch");
    }
    if (!Number.isInteger(options.seed) || options.seed < 0 || options.seed > 0xffffffff) {
      throw new Error("seed must be a 32-bit unsigned integer");
    }
    const tools = options.tools ?? [];
    if (new Set(tools.map((tool) => tool.name)).size !== tools.length) throw new Error("Tool names must be unique");
    const scriptNames = tools.map((tool) => tool.jsName ?? toCodemodeIdentifier(tool.name));
    if (new Set(scriptNames).size !== tools.length) throw new Error("Tool script names must be unique");
    const signal = options.signal;
    const events = (kind, payload) => {
      if (kind === "call") options.onCall(payload);
      else if (kind === "started") options.onStarted?.(payload);
      else options.onIdle?.(payload[0], payload[1]);
    };
    const run = call("codemode.sdk.start", this.#native, code, {
      startedAt: options.startedAt,
      seed: options.seed,
      tools: tools.map((tool) => ({ name: tool.name, jsName: tool.jsName, description: tool.description })),
      globals: (options.globals ?? []).map((global) => ({ name: global.name, spread: global.spread === true })),
      store: options.store,
      timeoutMs: options.timeoutMs,
      aborted: signal?.aborted === true,
      reason: abortMessage(signal),
      events,
    });
    let result = callAsync("codemode.sdk.result", run);
    if (signal !== undefined && !signal.aborted) {
      const onAbort = () => call("codemode.sdk.abort", run, abortMessage(signal));
      signal.addEventListener("abort", onAbort, { once: true });
      result = result.finally(() => signal.removeEventListener("abort", onAbort));
    }
    return {
      result,
      deliver: (seq, now, id, outcome) => call("codemode.sdk.deliver", run, seq, now, id, outcome),
      get finished() {
        return call("codemode.sdk.finished", run);
      },
    };
  }

  /** Aborts in-flight runs (they resolve with `kind: "aborted"`) and rejects new ones. */
  async close() {
    this.#closed = true;
    await callAsync("codemode.sdk.sandboxClose", this.#native);
  }
}

/** Runs JavaScript in pi-codemode's Boa VM on its own thread (upstream: QuickJS in a worker). */
export class CodemodeSandbox extends CodemodeSandboxBase {}

export class InlineCodemodeSandbox extends CodemodeSandboxBase {
  constructor(options = {}) {
    super(options);
    throw notEmbedded("InlineCodemodeSandbox");
  }
}

export class RemoteCodemodeSandbox extends CodemodeSandboxBase {
  constructor(options = {}) {
    super(options);
    throw notEmbedded("RemoteCodemodeSandbox");
  }
}

export function serveCodemodeRemote() {
  throw notEmbedded("serveCodemodeRemote");
}

export function loadQuickJSWasm() {
  return Promise.reject(notEmbedded("loadQuickJSWasm"));
}
