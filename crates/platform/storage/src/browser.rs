/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.813082
+ Revised: 	2026/12/26 19:38:39.120781
*/

//! The browser: `IndexedDB` holds the ledger, a block a row, and `localStorage` the settings. The tab that has the
//! ledger open holds a lock of the browser's until it closes, so a second one can't write beside it.

use crate::{Blocks, StoreError};
use js_sys::{Array, Promise, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

const SETTINGS: &str = "trebris-settings";

#[wasm_bindgen(inline_js = r#"
const DB = "trebris", STORE = "ledger", LOCK = "trebris-ledger";
// a page just reloaded finds its old self still holding the lock for a moment
const WAIT_MS = 2000;
let db = null;
export async function hold_ledger() {
  if (!navigator.locks) return true;
  const wait = new AbortController();
  const given_up = setTimeout(() => wait.abort(), WAIT_MS);
  return new Promise((resolve, reject) => {
    navigator.locks.request(LOCK, { signal: wait.signal }, () => {
      clearTimeout(given_up);
      resolve(true);
      return new Promise(() => {}); // kept until the page closes
    }).catch(err => wait.signal.aborted ? resolve(false) : reject(err));
  });
}
export async function read_ledger() {
  db = await new Promise((resolve, reject) => {
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(STORE, { autoIncrement: true });
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
  // asks the browser not to throw the ledger away when it runs short of room
  navigator.storage?.persist?.();
  return new Promise((resolve, reject) => {
    const req = db.transaction(STORE).objectStore(STORE).getAll();
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}
export function add_block(block) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, "readwrite", { durability: "strict" });
    tx.objectStore(STORE).add(block);
    tx.oncomplete = () => resolve();
    tx.onerror = tx.onabort = () => reject(tx.error);
  });
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn hold_ledger() -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn read_ledger() -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn add_block(block: Uint8Array) -> Result<Promise, JsValue>;
}

#[derive(Debug)]
pub(crate) struct Place;

impl Place {
    pub(crate) async fn open() -> Result<(Self, Blocks), StoreError> {
        if answer(hold_ledger()).await? != JsValue::TRUE {
            return Err(StoreError::InUse);
        }
        let rows = Array::from(&answer(read_ledger()).await?);
        let blocks = rows.iter().map(|row| Uint8Array::new(&row).to_vec()).collect();
        Ok((Self, blocks))
    }

    #[expect(
        clippy::unused_self,
        reason = "a folder has a key of its own, and both have one shape"
    )]
    pub(crate) fn key_name(&self) -> String {
        "ledger key".into()
    }

    pub(crate) async fn add(&mut self, block: &[u8]) -> Result<(), StoreError> {
        answer(add_block(Uint8Array::from(block))).await.map(drop)
    }

    pub(crate) fn settings() -> Option<String> {
        local()?.get_item(SETTINGS).ok()?
    }

    pub(crate) fn keep_settings(text: &str) -> Result<(), StoreError> {
        let local = local().ok_or_else(|| StoreError::Browser("no local storage".into()))?;
        local.set_item(SETTINGS, text).map_err(failed)
    }
}

fn local() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

async fn answer(promise: Result<Promise, JsValue>) -> Result<JsValue, StoreError> {
    JsFuture::from(promise.map_err(failed)?).await.map_err(failed)
}

#[expect(clippy::needless_pass_by_value, reason = "it is handed to map_err")]
fn failed(err: JsValue) -> StoreError {
    StoreError::Browser(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}
