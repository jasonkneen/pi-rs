// @earendil-works/pi-durable/storage/jsonl: the native JsonlStorage (pi_durable::storage::jsonl)
// over the caller's own ExecutionEnv filesystem object (src/dispatch/storage.rs).
import { call, JsonlCorruptionError, JsonlStoragePoisonedError } from "pi-durable:bridge";
import { storageMethods } from "pi-durable:internal/storage";

export { JsonlCorruptionError, JsonlStoragePoisonedError };

const stores = new WeakMap();

/** Durable Storage as append-only JSON Lines files in one directory. */
export class JsonlStorage {
  static async open(directory, fs, context, options = {}) {
    const store = await call(
      "storage.jsonlOpen",
      directory,
      fs,
      context,
      fs.cwd,
      fs.id,
      options.fsync === true,
    );
    const storage = new JsonlStorage();
    stores.set(storage, { store, closing: undefined });
    return storage;
  }
}

storageMethods(JsonlStorage, (storage) => stores.get(storage));
