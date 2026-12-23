//! A browser: the report posted by `fetch`, its clipboard (only on a secure page, and it doesn't say whether it worked), or a download.

use super::{Answer, set_text};
use crate::features::report::Exported;
use bevy::clipboard::Clipboard;
use presenter::Session;
use std::sync::PoisonError;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::js_sys::{Array, JsString};
use web_sys::wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, RequestInit, Response, Url};

pub fn platform() -> String {
    let agent = web_sys::window().and_then(|w| w.navigator().user_agent().ok());
    // The browser's name and version: what a paste or a download that fails depends on.
    format!("web ({})", agent.unwrap_or_default())
}

pub fn copy(clipboard: &mut Clipboard, report: String) -> Exported {
    if !web_sys::window().is_some_and(|w| w.is_secure_context()) {
        return Exported::Insecure;
    }
    set_text(clipboard, report, Exported::CopiedWeb)
}

/// Posts `report`; the browser answers when it likes.
pub fn send(url: &'static str, report: String, answer: Answer) {
    spawn_local(async move {
        let sent = post(url, &report).await;
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(sent);
    });
}

async fn post(url: &str, report: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "no window".to_owned())?;
    let request = RequestInit::new();
    request.set_method("POST");
    // A string is sent as plain text.
    request.set_body(&JsValue::from_str(report));
    let answer = JsFuture::from(window.fetch_with_str_and_init(url, &request))
        .await
        .map_err(|_| "no answer from the server".to_owned())?;
    let answer: Response = answer.dyn_into().map_err(|_| "not an answer".to_owned())?;
    if answer.ok() {
        Ok(())
    } else {
        let reason = match answer.text() {
            Ok(promise) => JsFuture::from(promise)
                .await
                .ok()
                .and_then(|t| t.as_string()),
            Err(_) => None,
        };
        Err(super::refused(answer.status(), &reason.unwrap_or_default()))
    }
}

pub fn save(_: &Session, name: &str, report: &str) -> Result<Exported, String> {
    download(name, report).ok_or_else(|| "the browser refused the download".to_owned())?;
    Ok(Exported::Downloaded(name.to_owned()))
}

/// A link to the text, clicked: the browser downloads it.
fn download(name: &str, report: &str) -> Option<()> {
    let parts = Array::of1(&JsString::from(report));
    let kind = BlobPropertyBag::new();
    kind.set_type("text/plain;charset=utf-8");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &kind).ok()?;
    let url = Url::create_object_url_with_blob(&blob).ok()?;
    let document = web_sys::window()?.document()?;
    let link = document.create_element("a").ok()?;
    let link: HtmlAnchorElement = link.dyn_into().ok()?;
    link.set_href(&url);
    link.set_download(name);
    link.click();
    // The download has the text by now.
    Url::revoke_object_url(&url).ok()
}
