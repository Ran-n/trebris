/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.651416
+ Revised: 	2026/12/26 19:38:39.078331
*/

//! The browser: an AES key it made and won't hand out (`extractable: false`) locks the vault key, and both wait in
//! `IndexedDB`. Scripts of this page can use that key but never read it.

use crate::KeeperError;
use js_sys::{Promise, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(inline_js = r#"
const DB = "trebris-keys", STORE = "keys";
function open() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(STORE);
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}
async function run(mode, work) {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, mode);
      const req = work(tx.objectStore(STORE));
      tx.oncomplete = () => resolve(req.result);
      tx.onerror = tx.onabort = () => reject(tx.error);
    });
  } finally { db.close(); }
}
export async function read_secret(name) {
  const held = await run("readonly", store => store.get(name));
  if (!held) return null;
  return new Uint8Array(await crypto.subtle.decrypt({ name: "AES-GCM", iv: held.iv }, held.lock, held.sealed));
}
export async function write_secret(name, bytes) {
  const lock = await crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const sealed = await crypto.subtle.encrypt({ name: "AES-GCM", iv }, lock, bytes);
  await run("readwrite", store => store.put({ lock, iv, sealed }, name));
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn read_secret(name: &str) -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn write_secret(name: &str, bytes: Uint8Array) -> Result<Promise, JsValue>;
}

pub(crate) async fn read(name: &str) -> Result<Option<Vec<u8>>, KeeperError> {
    let answer = JsFuture::from(read_secret(name).map_err(failed)?)
        .await
        .map_err(failed)?;
    Ok((!answer.is_null()).then(|| Uint8Array::new(&answer).to_vec()))
}

pub(crate) async fn write(name: &str, bytes: &[u8]) -> Result<(), KeeperError> {
    let promise = write_secret(name, Uint8Array::from(bytes)).map_err(failed)?;
    JsFuture::from(promise).await.map(drop).map_err(failed)
}

#[expect(clippy::needless_pass_by_value, reason = "it is handed to map_err")]
fn failed(err: JsValue) -> KeeperError {
    KeeperError(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}
