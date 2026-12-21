//! Limits are per transfer and count decoded payload bytes, not compressed wire sizes.
use crate::{error::AppError, models::HttpRequest};
use tokio::io::AsyncReadExt;
use tokio_util::io::ReaderStream;

pub const MAX_TRANSFER: u64 = 256 * 1024 * 1024;
const MAX_INLINE: usize = 8 * 1024 * 1024;
const MAX_FIELDS: usize = 1024;
const MAX_FILES: usize = 16;

pub fn validate(req: &HttpRequest) -> Result<u64, AppError> {
    let timeout = req.timeout_ms.unwrap_or(30_000);
    if !(100..=600_000).contains(&timeout) {
        return Err(AppError::Request(
            "Timeout must be between 100 and 600,000 ms".into(),
        ));
    }
    if req.params.len() + req.headers.len() + req.form_fields.len() + req.multipart.len()
        > MAX_FIELDS
    {
        return Err(AppError::Request("Request exceeds 1,024 fields".into()));
    }
    if req.body_mode == "multipart"
        && req
            .multipart
            .iter()
            .filter(|f| f.enabled && f.kind == "file")
            .count()
            > MAX_FILES
    {
        return Err(AppError::Request(
            "Multipart requests support up to 16 files".into(),
        ));
    }
    let fields = req
        .params
        .iter()
        .chain(&req.headers)
        .chain(&req.form_fields)
        .map(|f| f.key.len() + f.value.len())
        .sum::<usize>();
    let parts = req
        .multipart
        .iter()
        .map(|f| f.key.len() + f.value.len() + f.file_path.len())
        .sum::<usize>();
    let auth = &req.auth;
    let strings = [
        &req.method,
        &req.url,
        &req.body,
        &req.binary_path,
        &auth.bearer.token,
        &auth.basic.username,
        &auth.basic.password,
        &auth.api_key.key,
        &auth.api_key.value,
    ];
    if strings.iter().map(|s| s.len()).sum::<usize>() + fields + parts > MAX_INLINE {
        return Err(AppError::Request(
            "Request text exceeds 8 MiB. Use a file upload instead.".into(),
        ));
    }
    Ok(timeout)
}

/// Stream a fixed-length snapshot, even if the file grows during the upload.
pub async fn upload(path: &str, remaining: &mut u64) -> Result<(reqwest::Body, u64), AppError> {
    let read_error = |e: std::io::Error| AppError::FileRead(path.to_owned(), e.to_string());
    // Check before opening so pipes and devices cannot block a file worker.
    if !tokio::fs::metadata(path)
        .await
        .map_err(read_error)?
        .is_file()
    {
        return Err(AppError::Request(
            "Only regular files can be uploaded".into(),
        ));
    }
    let file = tokio::fs::File::open(path).await.map_err(read_error)?;
    let metadata = file.metadata().await.map_err(read_error)?;
    if !metadata.is_file() || metadata.len() > *remaining {
        return Err(AppError::Request(
            "Combined file uploads exceed 256 MiB".into(),
        ));
    }
    let len = metadata.len();
    *remaining -= len;
    Ok((
        reqwest::Body::wrap_stream(ReaderStream::new(file.take(len))),
        len,
    ))
}

pub fn check_response(size: u64) -> Result<(), AppError> {
    if size > MAX_TRANSFER {
        return Err(AppError::Request(
            "Response exceeds the 256 MiB download limit".into(),
        ));
    }
    Ok(())
}
