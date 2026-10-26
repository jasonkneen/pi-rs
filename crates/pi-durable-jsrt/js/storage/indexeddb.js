// @earendil-works/pi-durable/storage/indexeddb: not embedded. The native IndexedDB storage has
// browser (wasm32) and in-memory backends only; a backend over a JS IDBFactory is plan Tier 2.
export class IndexedDbStorage {
  static open() {
    return Promise.reject(new Error("not embedded: @earendil-works/pi-durable/storage/indexeddb (IndexedDbStorage)"));
  }

  constructor() {
    throw new Error("not embedded: @earendil-works/pi-durable/storage/indexeddb (IndexedDbStorage)");
  }
}
