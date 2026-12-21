use std::collections::{BTreeMap, HashMap};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use reqwest::header::{HeaderName, HeaderValue, CONTENT_TYPE};
use reqwest::{multipart, Client, Method, Url};
use url::form_urlencoded;

use super::{auth, limits, preview::Preview};
use crate::error::AppError;
use crate::models::{HttpRequest, HttpResponse, StreamChunk};
use tauri::ipc::Channel;
use tokio::io::AsyncWriteExt;

// Timeout is per operation. Only the two TLS policies need separate pools.
static CLIENT_POOL: LazyLock<Mutex<HashMap<bool, Client>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn get_or_create_client(danger_accept_invalid_certs: bool) -> Result<Client, AppError> {
    let mut pool = CLIENT_POOL.lock().unwrap();
    if let Some(client) = pool.get(&danger_accept_invalid_certs) {
        return Ok(client.clone());
    }

    let mut builder = Client::builder()
        .pool_max_idle_per_host(4)
        .tcp_keepalive(Some(Duration::from_secs(60)))
        .pool_idle_timeout(Some(Duration::from_secs(90)))
        .user_agent(concat!("RestIO/", env!("CARGO_PKG_VERSION")));

    // Intentional (CWE-295 / rust/disabled-certificate-check): RestIO is an API
    // client tool (like Postman / curl). Users need the ability to test localhost
    // and staging endpoints using self-signed TLS certificates. This setting defaults
    // to `false` and is strictly opt-in per request via UI toggle.
    if danger_accept_invalid_certs {
        builder = builder.danger_accept_invalid_certs(true);
    }

    let client = builder
        .build()
        .map_err(|e| AppError::Request(e.to_string()))?;

    pool.insert(danger_accept_invalid_certs, client.clone());
    Ok(client)
}

/// Content types we return as base64 rather than lossy UTF-8, so binary bodies
/// (images, PDFs, fonts, …) survive the trip and can be rendered in the UI.
fn is_binary(content_type: &str) -> bool {
    content_type.starts_with("image/")
        || content_type.starts_with("audio/")
        || content_type.starts_with("video/")
        || content_type.starts_with("font/")
        || content_type.starts_with("application/octet-stream")
        || content_type.starts_with("application/pdf")
        || content_type.starts_with("application/zip")
        || content_type.starts_with("application/wasm")
}

/// Threshold above which response bodies are streamed directly to disk to prevent OOM.
pub const STREAM_OFFLOAD_THRESHOLD: usize = 5 * 1024 * 1024; // 5 MB

/// Build the request from the UI's description, send it, and capture the
/// response together with its round-trip timing and byte size.
pub async fn execute(
    req: HttpRequest,
    app: Option<&tauri::AppHandle>,
    on_stream: Option<Channel<StreamChunk>>,
) -> Result<HttpResponse, AppError> {
    let timeout = Duration::from_millis(limits::validate(&req)?);
    tokio::time::timeout(timeout, transfer(req, app, on_stream))
        .await
        .map_err(|_| AppError::Request("Request timed out".into()))?
}

async fn transfer(
    req: HttpRequest,
    app: Option<&tauri::AppHandle>,
    on_stream: Option<Channel<StreamChunk>>,
) -> Result<HttpResponse, AppError> {
    let method = Method::from_bytes(req.method.trim().to_uppercase().as_bytes())
        .map_err(|_| AppError::InvalidMethod(req.method.clone()))?;

    let mut url = Url::parse(req.url.trim()).map_err(|e| AppError::InvalidUrl(e.to_string()))?;

    // Append enabled query parameters to whatever the URL already carries, plus
    // an API-key query param when that auth scheme is selected.
    {
        let mut pairs = url.query_pairs_mut();
        for p in &req.params {
            if p.enabled && !p.key.is_empty() {
                pairs.append_pair(&p.key, &p.value);
            }
        }
        if let Some((k, v)) = auth::query_pair(&req.auth) {
            pairs.append_pair(k, v);
        }
    }

    let client = get_or_create_client(req.danger_accept_invalid_certs)?;

    let host = url.host_str().unwrap_or("localhost").to_string();
    let path = url.path().to_string();
    let is_secure = url.scheme() == "https";

    let ws_id = if let Some(app) = app {
        use tauri::Manager;
        if let Some(db) = app.try_state::<crate::store::db::Db>() {
            db.active_workspace_id()
                .ok()
                .flatten()
                .unwrap_or_else(|| "default".to_string())
        } else {
            "default".to_string()
        }
    } else {
        "default".to_string()
    };

    let mut builder = client.request(method, url.clone());

    // Headers.
    let mut has_content_type = false;
    let mut has_cookie = false;
    for h in &req.headers {
        if h.enabled && !h.key.is_empty() {
            let name = HeaderName::from_bytes(h.key.trim().as_bytes())
                .map_err(|_| AppError::InvalidHeader(h.key.clone()))?;
            let value = HeaderValue::from_str(&h.value)
                .map_err(|_| AppError::InvalidHeader(h.key.clone()))?;
            if matches!(req.body_mode.as_str(), "multipart" | "binary")
                && (name == reqwest::header::CONTENT_LENGTH
                    || name == reqwest::header::TRANSFER_ENCODING)
            {
                continue; // Let the streaming body determine framing.
            }
            if name == CONTENT_TYPE {
                has_content_type = true;
            }
            if name == reqwest::header::COOKIE {
                has_cookie = true;
            }
            builder = builder.header(name, value);
        }
    }

    // Attach matching cookies from SQLite cookie jar if enabled
    if req.use_cookie_jar && !has_cookie {
        if let Some(app) = app {
            use tauri::Manager;
            if let Some(db) = app.try_state::<crate::store::db::Db>() {
                if let Ok(matched) = db.get_cookies_for_request(&ws_id, &host, &path, is_secure) {
                    if !matched.is_empty() {
                        let header_str = super::cookies::build_cookie_header(&matched);
                        if let Ok(val) = HeaderValue::from_str(&header_str) {
                            builder = builder.header(reqwest::header::COOKIE, val);
                        }
                    }
                }
            }
        }
    }

    // Authorization (Bearer / Basic / API-key-in-header). Values are already
    // {{var}}-resolved by the frontend; see `http::auth`.
    builder = auth::apply(builder, &req.auth);

    // Body. Build it per the selected mode, setting a sensible Content-Type only
    // when the user hasn't pinned one via a header. `multipart` is the exception:
    // reqwest sets its own `multipart/form-data; boundary=…` header, so we never
    // touch Content-Type for it. Files (multipart + binary) are read here, from
    // the path the UI stored — their bytes never live in the collection.
    let mut remaining = limits::MAX_TRANSFER;
    match req.body_mode.as_str() {
        "json" if !req.body.is_empty() => {
            if !has_content_type {
                builder = builder.header(CONTENT_TYPE, "application/json");
            }
            builder = builder.body(req.body);
        }
        "text" if !req.body.is_empty() => {
            if !has_content_type {
                builder = builder.header(CONTENT_TYPE, "text/plain; charset=utf-8");
            }
            builder = builder.body(req.body);
        }
        "form" => {
            let mut enc = form_urlencoded::Serializer::new(String::new());
            for f in &req.form_fields {
                if f.enabled && !f.key.is_empty() {
                    enc.append_pair(&f.key, &f.value);
                }
            }
            if !has_content_type {
                builder = builder.header(CONTENT_TYPE, "application/x-www-form-urlencoded");
            }
            builder = builder.body(enc.finish());
        }
        "multipart" => {
            let mut form = multipart::Form::new();
            for f in &req.multipart {
                if !f.enabled || f.key.is_empty() {
                    continue;
                }
                if f.kind == "file" {
                    if f.file_path.is_empty() {
                        continue;
                    }
                    let (body, len) = limits::upload(&f.file_path, &mut remaining).await?;
                    let part = multipart::Part::stream_with_length(body, len)
                        .file_name(file_name_of(&f.file_path))
                        .mime_str(mime_for_path(&f.file_path))
                        .map_err(|e| AppError::Request(e.to_string()))?;
                    form = form.part(f.key.clone(), part);
                } else {
                    form = form.text(f.key.clone(), f.value.clone());
                }
            }
            builder = builder.multipart(form);
        }
        "binary" if !req.binary_path.is_empty() => {
            let (body, len) = limits::upload(&req.binary_path, &mut remaining).await?;
            if !has_content_type {
                builder = builder.header(CONTENT_TYPE, "application/octet-stream");
            }
            builder = builder
                .header(reqwest::header::CONTENT_LENGTH, len)
                .body(body);
        }
        // "none", empty bodies, or an unknown mode → send no body.
        _ => {}
    }

    let start = Instant::now();
    let resp = builder
        .send()
        .await
        .map_err(|e| AppError::Request(friendly(&e)))?;

    let status = resp.status();
    let status_text = status.canonical_reason().unwrap_or("").to_string();

    let mut headers = BTreeMap::new();
    for (name, value) in resp.headers() {
        headers.insert(
            name.as_str().to_string(),
            value.to_str().unwrap_or("").to_string(),
        );
    }

    // Capture Set-Cookie headers and update cookie jar if enabled
    let mut response_cookies = Vec::new();
    for cookie_header in resp.headers().get_all(reqwest::header::SET_COOKIE) {
        if let Ok(raw_str) = cookie_header.to_str() {
            if let Some((parsed_cookie, is_expired)) =
                super::cookies::parse_set_cookie(raw_str, resp.url(), &ws_id)
            {
                if req.use_cookie_jar {
                    if let Some(app) = app {
                        use tauri::Manager;
                        if let Some(db) = app.try_state::<crate::store::db::Db>() {
                            if is_expired {
                                let _ = db.delete_cookie(
                                    &ws_id,
                                    &parsed_cookie.domain,
                                    &parsed_cookie.path,
                                    &parsed_cookie.name,
                                );
                            } else {
                                let _ = db.upsert_cookie(&parsed_cookie);
                            }
                        }
                    }
                }
                response_cookies.push(parsed_cookie);
            }
        }
    }

    let content_type = headers
        .get("content-type")
        .map(|v| v.to_lowercase())
        .unwrap_or_default();

    let expected = resp.content_length().unwrap_or_default();
    limits::check_response(expected)?;
    let mut resp = resp;
    let mut size_bytes = 0u64;
    let mut bytes = Vec::new();
    let mut download = None;
    let mut preview = Preview::new(&content_type);
    let on_stream = on_stream.filter(|_| !is_binary(&content_type));

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| AppError::Request(friendly(&e)))?
    {
        size_bytes += chunk.len() as u64;
        limits::check_response(size_bytes)?;
        if let Some(channel) = &on_stream {
            preview.send(channel, &chunk, start.elapsed().as_millis() as u64);
        }
        if download.is_none() && expected.max(size_bytes) >= STREAM_OFFLOAD_THRESHOLD as u64 {
            let mut file = PendingDownload::new(app, &content_type)?;
            file.write(&bytes).await?;
            bytes = Vec::new();
            download = Some(file);
        }
        if let Some(file) = &mut download {
            file.write(&chunk).await?;
        } else {
            bytes.extend_from_slice(&chunk);
        }
    }

    let (body, body_encoding, saved_path) = if let Some(file) = download {
        (String::new(), "file", Some(file.finish().await?))
    } else if is_binary(&content_type) {
        (
            base64::engine::general_purpose::STANDARD.encode(bytes),
            "base64",
            None,
        )
    } else {
        (
            String::from_utf8(bytes)
                .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
            "utf8",
            None,
        )
    };

    let time_ms = start.elapsed().as_millis() as u64;

    Ok(HttpResponse {
        status: status.as_u16(),
        status_text,
        time_ms,
        size_bytes,
        headers,
        body,
        body_encoding: body_encoding.into(),
        saved_path,
        cookies: response_cookies,
    })
}

/// TempPath removes incomplete files on any early return, timeout, or task cancellation.
struct PendingDownload {
    file: tokio::fs::File,
    path: tempfile::TempPath,
}

fn storage_error(e: std::io::Error) -> AppError {
    AppError::Storage(e.to_string())
}

impl PendingDownload {
    fn new(app: Option<&tauri::AppHandle>, content_type: &str) -> Result<Self, AppError> {
        let path = crate::store::download_path_for(app, content_type)?;
        let (file, path) = tempfile::Builder::new()
            .prefix("restio-response-")
            .suffix(&format!(".{}", crate::store::ext_for(content_type)))
            .tempfile_in(path.parent().unwrap_or_else(|| std::path::Path::new(".")))
            .map_err(storage_error)?
            .into_parts();
        Ok(Self {
            file: tokio::fs::File::from_std(file),
            path,
        })
    }

    async fn write(&mut self, bytes: &[u8]) -> Result<(), AppError> {
        self.file.write_all(bytes).await.map_err(storage_error)
    }

    async fn finish(mut self) -> Result<String, AppError> {
        self.file.flush().await.map_err(storage_error)?;
        drop(self.file);
        let path = self.path.keep().map_err(|e| storage_error(e.error))?;
        Ok(path.to_string_lossy().into_owned())
    }
}

/// The final path segment, used as the multipart part's `filename`. Falls back
/// to `"file"` for a pathless string.
fn file_name_of(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file")
        .to_string()
}

/// Infer a sensible MIME Content-Type from a file's extension for multipart uploads.
fn mime_for_path(path: &str) -> &'static str {
    let p = std::path::Path::new(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "json" => "application/json",
        "html" | "htm" => "text/html",
        "txt" | "text" | "log" => "text/plain",
        "xml" => "application/xml",
        "csv" => "text/csv",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "gz" => "application/gzip",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// Turn a reqwest error into a short, user-facing message.
fn friendly(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "Request timed out".to_string()
    } else if e.is_connect() {
        "Could not connect to the host".to_string()
    } else {
        e.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{HttpRequest, KeyValue, RequestAuth};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// In-process mock HTTP server on an ephemeral loopback port for fully offline testing.
    struct MockServer {
        port: u16,
        shutdown: std::sync::mpsc::Sender<()>,
    }

    impl MockServer {
        fn start<F>(handler: F) -> Self
        where
            F: Fn(&str, &[u8]) -> (u16, Vec<(&'static str, &'static str)>, Vec<u8>)
                + Send
                + Sync
                + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
            let port = listener.local_addr().unwrap().port();
            let (tx, rx) = std::sync::mpsc::channel();
            let handler = std::sync::Arc::new(handler);

            thread::spawn(move || {
                let _ = listener.set_nonblocking(true);
                while rx.try_recv().is_err() {
                    if let Ok((mut stream, _)) = listener.accept() {
                        let h = handler.clone();
                        thread::spawn(move || {
                            let mut buf = Vec::with_capacity(4096);
                            let mut temp = [0u8; 2048];
                            let _ = stream
                                .set_read_timeout(Some(std::time::Duration::from_millis(150)));
                            while let Ok(n) = stream.read(&mut temp) {
                                if n == 0 {
                                    break;
                                }
                                buf.extend_from_slice(&temp[..n]);
                                if let Some(end) = buf.windows(4).position(|b| b == b"\r\n\r\n") {
                                    let headers =
                                        String::from_utf8_lossy(&buf[..end]).to_lowercase();
                                    let len = headers
                                        .lines()
                                        .find_map(|line| {
                                            line.strip_prefix("content-length:")?
                                                .trim()
                                                .parse::<usize>()
                                                .ok()
                                        })
                                        .unwrap_or(0);
                                    if buf.len() >= end + 4 + len {
                                        break;
                                    }
                                }
                            }
                            let req_text = String::from_utf8_lossy(&buf).to_string();
                            let (status, headers, body) = h(&req_text, &buf);
                            let mut resp = format!("HTTP/1.1 {status} OK\r\nConnection: close\r\n");
                            if !headers.iter().any(|(name, _)| {
                                name.eq_ignore_ascii_case("content-length")
                                    || name.eq_ignore_ascii_case("transfer-encoding")
                            }) {
                                resp.push_str(&format!("Content-Length: {}\r\n", body.len()));
                            }
                            for (k, v) in headers {
                                resp.push_str(&format!("{k}: {v}\r\n"));
                            }
                            resp.push_str("\r\n");
                            let _ = stream.write_all(resp.as_bytes());
                            let _ = stream.write_all(&body);
                            let _ = stream.flush();
                        });
                    }
                    thread::sleep(std::time::Duration::from_millis(5));
                }
            });

            MockServer { port, shutdown: tx }
        }

        fn url(&self, path: &str) -> String {
            format!("http://127.0.0.1:{}{}", self.port, path)
        }
    }

    impl Drop for MockServer {
        fn drop(&mut self) {
            let _ = self.shutdown.send(());
        }
    }

    /// Run an async body on a throwaway multi-thread runtime (avoids needing
    /// tokio's `macros` feature / `#[tokio::test]`).
    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn req(method: &str, url: &str) -> HttpRequest {
        HttpRequest {
            method: method.to_string(),
            url: url.to_string(),
            params: vec![],
            headers: vec![],
            body_mode: "none".to_string(),
            body: String::new(),
            form_fields: vec![],
            multipart: vec![],
            binary_path: String::new(),
            auth: RequestAuth::default(),
            danger_accept_invalid_certs: false,
            use_cookie_jar: true,
            timeout_ms: None,
            pre_request_script: None,
            test_script: None,
        }
    }

    #[test]
    fn performs_a_real_get() {
        let server = MockServer::start(|_req, _| {
            (
                200,
                vec![("Content-Type", "text/plain")],
                b"Mock Server Response".to_vec(),
            )
        });
        let res =
            block_on(execute(req("GET", &server.url("/")), None, None)).expect("request succeeds");
        assert_eq!(res.status, 200);
        assert!(res.size_bytes > 0);
        assert!(res.body.contains("Mock Server Response"));
    }

    #[test]
    fn appends_query_params() {
        let server = MockServer::start(|req, _| {
            (
                200,
                vec![("Content-Type", "application/json")],
                format!("{{\"echo\": {:?}}}", req).into_bytes(),
            )
        });
        let mut r = req("GET", &server.url("/get"));
        r.params.push(KeyValue {
            key: "hello".to_string(),
            value: "world".to_string(),
            enabled: true,
        });
        let res = block_on(execute(r, None, None)).expect("request succeeds");
        assert_eq!(res.status, 200);
        assert!(res.body.contains("hello=world"));
    }

    #[test]
    fn sends_urlencoded_form() {
        let server = MockServer::start(|req, _| {
            (
                200,
                vec![("Content-Type", "application/json")],
                format!("{{\"echo\": {:?}}}", req).into_bytes(),
            )
        });
        let mut r = req("POST", &server.url("/post"));
        r.body_mode = "form".to_string();
        r.form_fields.push(KeyValue {
            key: "greeting".to_string(),
            value: "hello world".to_string(),
            enabled: true,
        });
        r.form_fields.push(KeyValue {
            key: "skip".to_string(),
            value: "nope".to_string(),
            enabled: false,
        });
        let res = block_on(execute(r, None, None)).expect("request succeeds");
        assert_eq!(res.status, 200);
        assert!(res.body.contains("greeting=hello+world"));
        assert!(res.body.contains("application/x-www-form-urlencoded"));
        assert!(!res.body.contains("skip"), "disabled rows are omitted");
    }

    #[test]
    fn uploads_a_binary_body_from_a_path() {
        let server = MockServer::start(|req, body| {
            (
                200,
                vec![("Content-Type", "application/json")],
                format!(
                    "{{\"body\": {:?}, \"header\": {:?}}}",
                    String::from_utf8_lossy(body),
                    req
                )
                .into_bytes(),
            )
        });
        let path = std::env::temp_dir().join("restio_binary_upload.txt");
        std::fs::write(&path, b"binary-body-contents").expect("write temp file");
        let mut r = req("POST", &server.url("/post"));
        r.body_mode = "binary".to_string();
        r.binary_path = path.to_string_lossy().into_owned();
        let res = block_on(execute(r, None, None)).expect("request succeeds");
        assert_eq!(res.status, 200);
        assert!(res.body.contains("binary-body-contents"));
        assert!(res.body.contains("application/octet-stream"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn uploads_multipart_text_and_file() {
        use crate::models::MultipartField;
        let server = MockServer::start(|req, _| {
            (
                200,
                vec![("Content-Type", "application/json")],
                format!("{{\"echo\": {:?}}}", req).into_bytes(),
            )
        });
        let path = std::env::temp_dir().join("restio_multipart_upload.txt");
        std::fs::write(&path, b"file-part-contents").expect("write temp file");
        let mut r = req("POST", &server.url("/post"));
        r.body_mode = "multipart".to_string();
        r.multipart.push(MultipartField {
            key: "field".to_string(),
            kind: "text".to_string(),
            value: "text-part".to_string(),
            file_path: String::new(),
            enabled: true,
        });
        r.multipart.push(MultipartField {
            key: "upload".to_string(),
            kind: "file".to_string(),
            value: String::new(),
            file_path: path.to_string_lossy().into_owned(),
            enabled: true,
        });
        let res = block_on(execute(r, None, None)).expect("request succeeds");
        assert_eq!(res.status, 200);
        assert!(res.body.contains("text-part"));
        assert!(res.body.contains("restio_multipart_upload.txt"));
        assert!(res.body.contains("file-part-contents"));
        assert!(res.body.contains("multipart/form-data"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn applies_bearer_and_basic_and_apikey_auth() {
        use crate::models::{ApiKeyAuth, BasicAuth, BearerAuth};
        let server = MockServer::start(|req, _| {
            (
                200,
                vec![("Content-Type", "application/json")],
                format!("{{\"request\": {:?}}}", req).into_bytes(),
            )
        });

        // Bearer → Authorization: Bearer <token>.
        let mut r = req("GET", &server.url("/get"));
        r.auth.auth_type = "bearer".to_string();
        r.auth.bearer = BearerAuth {
            token: "TKN123".to_string(),
        };
        let res = block_on(execute(r, None, None)).expect("succeeds");
        assert!(res.body.contains("Bearer TKN123"));

        // Basic → Authorization: Basic base64(user:pass). base64("user:pass").
        let mut r = req("GET", &server.url("/get"));
        r.auth.auth_type = "basic".to_string();
        r.auth.basic = BasicAuth {
            username: "user".to_string(),
            password: "pass".to_string(),
        };
        let res = block_on(execute(r, None, None)).expect("succeeds");
        assert!(res.body.contains("Basic dXNlcjpwYXNz"));

        // API key in header.
        let mut r = req("GET", &server.url("/get"));
        r.auth.auth_type = "apikey".to_string();
        r.auth.api_key = ApiKeyAuth {
            key: "X-Api-Key".to_string(),
            value: "s3cret".to_string(),
            add_to: "header".to_string(),
        };
        let res = block_on(execute(r, None, None)).expect("succeeds");
        assert!(res.body.contains("X-Api-Key: s3cret") || res.body.contains("x-api-key: s3cret"));

        // API key in query.
        let mut r = req("GET", &server.url("/get"));
        r.auth.auth_type = "apikey".to_string();
        r.auth.api_key = ApiKeyAuth {
            key: "api_key".to_string(),
            value: "qval".to_string(),
            add_to: "query".to_string(),
        };
        let res = block_on(execute(r, None, None)).expect("succeeds");
        assert!(res.body.contains("api_key=qval"));
    }

    #[test]
    fn rejects_a_bad_url() {
        let err = block_on(execute(req("GET", "not a url"), None, None)).unwrap_err();
        assert!(matches!(err, AppError::InvalidUrl(_)));
    }

    #[test]
    fn returns_binary_as_base64() {
        let binary_payload = vec![137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13];
        let payload_clone = binary_payload.clone();
        let server = MockServer::start(move |_, _| {
            (
                200,
                vec![("Content-Type", "image/png")],
                payload_clone.clone(),
            )
        });
        let res =
            block_on(execute(req("GET", &server.url("/image.png")), None, None)).expect("succeeds");
        assert_eq!(res.status, 200);
        assert_eq!(res.body_encoding, "base64");
        assert_eq!(res.size_bytes, binary_payload.len() as u64);
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&res.body)
            .expect("body is valid base64");
        assert_eq!(
            decoded, binary_payload,
            "decoded bytes match original binary"
        );
    }

    #[test]
    fn aborting_cancels_an_in_flight_request() {
        let server = MockServer::start(|_, _| {
            std::thread::sleep(std::time::Duration::from_secs(3));
            (200, vec![], b"done".to_vec())
        });
        block_on(async {
            let task = tokio::spawn(async move {
                execute(req("GET", &server.url("/delay")), None, None).await
            });
            let abort = task.abort_handle();
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            abort.abort();
            let joined = task.await;
            assert!(joined.is_err(), "task should not have completed");
            assert!(
                joined.unwrap_err().is_cancelled(),
                "join error should be cancellation"
            );
        });
    }

    #[test]
    fn rejects_invalid_timeouts_and_large_inputs_before_network_io() {
        let mut r = req("POST", "https://example.test");
        assert_eq!(limits::validate(&r).unwrap(), 30_000);
        for invalid in [0, 99, 600_001, u64::MAX] {
            r.timeout_ms = Some(invalid);
            assert!(limits::validate(&r).is_err());
        }
        r.timeout_ms = Some(600_000);
        assert!(limits::validate(&r).is_ok());
        r.body = "a".repeat(8 * 1024 * 1024);
        assert!(limits::validate(&r).is_err());
        assert!(limits::check_response(limits::MAX_TRANSFER).is_ok());
        assert!(limits::check_response(limits::MAX_TRANSFER + 1).is_err());
    }

    #[test]
    fn rejects_excessive_declared_size_without_downloading() {
        let server = MockServer::start(|_, _| (200, vec![("Content-Length", "268435457")], vec![]));
        let err = block_on(execute(req("GET", &server.url("/large")), None, None)).unwrap_err();
        assert!(err.to_string().contains("256 MiB"));
    }

    #[test]
    fn spills_chunked_response_without_losing_bytes() {
        let server = MockServer::start(|_, _| {
            let mut encoded = b"3\r\nabc\r\n500000\r\n".to_vec();
            encoded.resize(encoded.len() + STREAM_OFFLOAD_THRESHOLD, b'x');
            encoded.extend_from_slice(b"\r\n3\r\nend\r\n0\r\n\r\n");
            (200, vec![("Transfer-Encoding", "chunked")], encoded)
        });
        let res = block_on(execute(req("GET", &server.url("/unknown")), None, None)).unwrap();
        let path = res.saved_path.unwrap();
        let content = std::fs::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(content.len(), STREAM_OFFLOAD_THRESHOLD + 6);
        assert_eq!(res.size_bytes, content.len() as u64);
        assert!(content.starts_with(b"abc") && content.ends_with(b"end"));
    }

    #[test]
    fn cancelling_removes_incomplete_downloads() {
        block_on(async {
            let mut download = PendingDownload::new(None, "text/plain").unwrap();
            let path = download.path.to_path_buf();
            download.write(b"partial").await.unwrap();
            assert!(path.exists());
            let task = tokio::spawn(async move {
                std::future::pending::<()>().await;
                download.finish().await
            });
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            assert!(!path.exists());
        });
    }

    #[test]
    fn file_budget_is_shared_across_parts() {
        let file = tempfile::NamedTempFile::new().unwrap();
        file.as_file().set_len(4).unwrap();
        block_on(async {
            let mut remaining = 7;
            let path = file.path().to_str().unwrap();
            let (_, len) = limits::upload(path, &mut remaining).await.unwrap();
            assert_eq!(len, 4);
            assert_eq!(remaining, 3);
            assert!(limits::upload(path, &mut remaining).await.is_err());
        });
    }

    #[test]
    fn timeout_applies_before_response_headers() {
        let server = MockServer::start(|_, _| {
            thread::sleep(Duration::from_millis(500));
            (200, vec![], vec![])
        });
        let mut r = req("GET", &server.url("/delay"));
        r.timeout_ms = Some(100);
        let err = block_on(execute(r, None, None)).unwrap_err();
        assert!(err.to_string().contains("timed out"));
    }

    #[test]
    fn offloads_large_response_to_file() {
        let server = MockServer::start(|_, _| {
            let large = vec![b'A'; 6 * 1024 * 1024];
            (
                200,
                vec![("Content-Type", "application/octet-stream")],
                large,
            )
        });
        let res =
            block_on(execute(req("GET", &server.url("/large")), None, None)).expect("succeeds");
        assert_eq!(res.status, 200);
        assert_eq!(res.body_encoding, "file");
        assert_eq!(res.size_bytes, 6 * 1024 * 1024);
        assert!(res.body.is_empty(), "body string in memory should be empty");
        assert!(res.saved_path.is_some(), "saved_path should be populated");
        let path = std::path::PathBuf::from(res.saved_path.unwrap());
        assert!(path.exists());
        let meta = std::fs::metadata(&path).unwrap();
        assert_eq!(meta.len(), 6 * 1024 * 1024);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    #[ignore = "hits badssl.com for external TLS cert check; run with `cargo test -- --ignored`"]
    fn allows_self_signed_cert_when_danger_flag_enabled() {
        let mut r = req("GET", "https://self-signed.badssl.com/");
        r.danger_accept_invalid_certs = true;
        let res = block_on(execute(r, None, None));
        assert!(
            res.is_ok(),
            "Request with invalid cert allowed should succeed: {:?}",
            res.err()
        );
    }

    #[test]
    fn captures_set_cookie_and_returns_in_response() {
        let server = MockServer::start(|_req, _| {
            (
                200,
                vec![
                    ("Set-Cookie", "session=xyz987; Path=/; HttpOnly"),
                    ("Content-Type", "text/plain"),
                ],
                b"ok".to_vec(),
            )
        });

        let res = block_on(execute(req("GET", &server.url("/api")), None, None)).unwrap();
        assert_eq!(res.status, 200);
        assert_eq!(res.cookies.len(), 1);
        let c = &res.cookies[0];
        assert_eq!(c.name, "session");
        assert_eq!(c.value, "xyz987");
        assert!(c.http_only);
    }
}
