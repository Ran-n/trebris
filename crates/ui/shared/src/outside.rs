/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.849817
+ Revised: 	2026/12/26 21:10:22.498651
*/

//! What leaves the app and what comes into it: text to the clipboard, files, and pages in the browser.

use dioxus::prelude::*;

/// Puts `text` on the clipboard. The page does it, inside the tap that asked.
pub fn copy(text: &str) {
    let text = serde_json::Value::from(text);
    // an old web view has no clipboard of its own, and one without a secure address refuses
    document::eval(&format!(
        "const text = {text};
         const old = () => {{
           const area = document.body.appendChild(document.createElement('textarea'));
           area.value = text; area.select(); document.execCommand('copy'); area.remove();
         }};
         navigator.clipboard ? navigator.clipboard.writeText(text).catch(old) : old();"
    ));
}

/// Opens `url` in the browser. The app's web view hands links to it.
pub fn open_page(url: &str) {
    let url = serde_json::Value::from(url);
    document::eval(&format!(
        "const link = document.body.appendChild(document.createElement('a'));
         link.href = {url}; link.target = '_blank'; link.rel = 'noopener'; link.click(); link.remove();"
    ));
}

/// Lets the person choose a file and answers with its text; `None` when they choose none, or it is no text.
pub async fn read_file() -> Option<String> {
    let chosen = document::eval(
        "return await new Promise((done) => {
           const ask = document.body.appendChild(document.createElement('input'));
           ask.type = 'file'; ask.hidden = true;
           ask.onchange = async () => { const file = ask.files[0]; ask.remove(); done(file ? await file.text() : null); };
           ask.oncancel = () => { ask.remove(); done(null); };
           ask.click();
         });",
    );
    chosen.join::<Option<String>>().await.ok().flatten()
}

/// Saves `text` as `name` in the person's downloads; answers where, or `None` when it can't.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub async fn save_file(name: &str, text: &str) -> Option<String> {
    let (file, body) = (serde_json::Value::from(name), serde_json::Value::from(text));
    // on Android `MainActivity.kt` writes the file; a browser downloads it
    let saved = document::eval(&format!(
        "const name = {file}, text = {body};
         if (window.TrebrisFiles) return window.TrebrisFiles.save(name, text);
         const link = document.createElement('a');
         link.href = URL.createObjectURL(new Blob([text], {{type: 'application/octet-stream'}}));
         link.download = name; link.click();
         setTimeout(() => URL.revokeObjectURL(link.href), 60000);
         return true;"
    ))
    .join::<bool>()
    .await;
    saved.ok()?.then(|| name.into())
}

/// Saves `text` as `name` in the person's downloads; answers where, or `None` when it can't.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub async fn save_file(name: &str, text: &str) -> Option<String> {
    let path = trebris_paths::free_download(name)?;
    let written = std::fs::write(&path, text);
    written
        .inspect_err(|err| tracing::error!(%err, "the file could not be saved"))
        .ok()
        .map(|()| path.display().to_string())
}
