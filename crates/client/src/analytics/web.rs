//! A browser: the analytics posted by `fetch` as gzipped bytes.

use super::Answer;
use std::sync::PoisonError;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::wasm_bindgen::{JsCast, JsValue};
use web_sys::{RequestInit, Response};

/// Posts `bytes`; the browser answers when it likes.
pub fn send(url: &'static str, bytes: Vec<u8>, answer: Answer) {
    spawn_local(async move {
        let sent = post(url, &bytes).await;
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(sent);
    });
}

async fn post(url: &str, bytes: &[u8]) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "no window".to_owned())?;
    let array = js_sys::Uint8Array::from(bytes);
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_body(&JsValue::from(array));
    // The server expects gzip; the bytes already are.
    let headers = js_sys::Object::new();
    js_sys::Reflect::set(
        &headers,
        &JsValue::from_str("Content-Type"),
        &JsValue::from_str("application/gzip"),
    )
    .map_err(|_| "no content type".to_owned())?;
    js_sys::Reflect::set(
        &headers,
        &JsValue::from_str("Content-Encoding"),
        &JsValue::from_str("gzip"),
    )
    .map_err(|_| "no content encoding".to_owned())?;
    request.set_headers(&headers);
    let answer = JsFuture::from(window.fetch_with_str_and_init(url, &request))
        .await
        .map_err(|_| "no answer from the server".to_owned())?;
    let answer: Response = answer.dyn_into().map_err(|_| "not an answer".to_owned())?;
    if answer.ok() {
        Ok(())
    } else {
        Err(format!("HTTP {}", answer.status()))
    }
}
