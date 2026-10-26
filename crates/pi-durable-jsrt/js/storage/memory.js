// @earendil-works/pi-durable/storage/memory: MemoryStorage backed by the native
// pi_durable::storage::MemoryStorage of the in-process service (examples/support/memory_bridge.rs).
// Port of scripts/stock/durable-memory-adapter.mjs without the upstream source class: every
// instance, subclasses included, owns one native store. A plain instance is shared with a native
// Session directly (`nativeMemoryHandle`); a subclass or an instance with own method overrides is
// called through its JS methods, which reach the native store through `super`.
import { nativeTransport } from "pi-durable:internal/transport";
import { handle, objectFor } from "pi-durable:internal/handles";

const stores = new WeakMap();
const methods = [
  "commit",
  "mintId",
  "conversation",
  "scanConversations",
  "entry",
  "findLatestHeadMarker",
  "scanEntries",
  "task",
  "scanTasks",
  "submission",
  "scanSubmissions",
  "submissionByRequest",
  "findDocument",
  "document",
  "scanDocuments",
  "close",
];

function store(storage) {
  const held = stores.get(storage);
  if (held === undefined) throw new TypeError("Not a MemoryStorage");
  return held;
}

/** In-memory Storage: committed state lives in the native store and ends with the process. */
export class MemoryStorage {
  constructor() {
    stores.set(this, { id: nativeTransport.sync("memory.new") });
  }

  /** Whether `close()` ran; tests reopen a store by setting it back to `false`. */
  get closed() {
    return nativeTransport.sync("memory.closed", { memory: store(this).id });
  }

  set closed(value) {
    nativeTransport.sync("memory.setClosed", { memory: store(this).id, closed: value === true });
  }
}

for (const method of methods) {
  Object.defineProperty(MemoryStorage.prototype, method, {
    configurable: true,
    writable: true,
    value: function (...args) {
      const held = store(this);
      const context = args.pop();
      let adopt;
      if (method === "commit") adopt = handle(args.splice(1, 1)[0]);
      return nativeTransport.request("memory.call", { memory: held.id, operation: method, args, adopt }, context);
    },
  });
}

/** The native store a Session may use directly: a plain MemoryStorage without own method overrides. */
export function nativeMemoryHandle(storage) {
  const held = stores.get(storage);
  return held !== undefined &&
    Object.getPrototypeOf(storage) === MemoryStorage.prototype &&
    methods.every((method) => !Object.hasOwn(storage, method))
    ? held.id
    : undefined;
}

nativeTransport.register("memory.adopt", (args) => {
  objectFor(args.callback)(args.seq);
  return null;
});
