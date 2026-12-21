use tauri::http::header::{HeaderValue, CONTENT_SECURITY_POLICY};
use tauri::{Runtime, WebviewWindow, WebviewWindowBuilder};

// Tauri injects the configured CSP and bootstrap hashes into HTML responses.
// Workers instead take their CSP from the response serving the worker script.
// The production worker is self-contained, including its QuickJS WASM bytes.
const WORKER_POLICY: &str =
    "default-src 'none'; script-src 'wasm-unsafe-eval'; connect-src 'none'; worker-src 'none'";

pub fn create<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<WebviewWindow<R>> {
    WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
        .on_web_resource_request(|request, response| {
            if request.uri().path().starts_with("/_app/immutable/workers/") {
                response.headers_mut().insert(
                    CONTENT_SECURITY_POLICY,
                    HeaderValue::from_static(WORKER_POLICY),
                );
            }
        })
        .build()
}
