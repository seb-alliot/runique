//! Aegis: extraction and normalization of the request body (multipart, urlencoded, JSON, GET).
use std::{collections::HashMap, path::Path};

use axum::{
    body::{Body, Bytes},
    extract::{FromRequest, Multipart},
    http::{Method, Request, StatusCode, header::CONTENT_LENGTH},
};
use form_urlencoded;
use http_body_util::BodyExt;

use super::{BodyRefusal, multipart::parse_multipart_guarded};
use crate::{
    aliases::{ARuniqueConfig, StrMap, StrVecMap},
    forms::prisme::staging::Lease,
    translation::t,
};

/// Aegis: unique extraction of the body (multipart/urlencoded/json) and normalization.
/// On GET/HEAD, data is read from query params (including CSRF token).
pub async fn aegis<S>(
    req: Request<Body>,
    state: &S,
    config: ARuniqueConfig,
    content_type: &str,
) -> Result<StrVecMap, BodyRefusal>
where
    S: Send + Sync,
{
    aegis_guarded(req, state, config, content_type, None)
        .await
        .map(|(data, _staging)| data)
}

/// `aegis`, refusing to write an uploaded file before a valid `csrf_token`
/// field when `upload_gate` holds the session token (see `parse_multipart_guarded`).
pub(crate) async fn aegis_guarded<S>(
    req: Request<Body>,
    state: &S,
    config: ARuniqueConfig,
    content_type: &str,
    upload_gate: Option<&str>,
) -> Result<(StrVecMap, Option<Lease>), BodyRefusal>
where
    S: Send + Sync,
{
    if req.method() == Method::GET || req.method() == Method::HEAD {
        let query = req.uri().query().unwrap_or("");
        let read = serde_urlencoded::from_str::<StrMap>(query);
        return Ok((
            single_values(read, |error| crate::log::forms::query_not_read(error)),
            None,
        ));
    }

    // A body announced over the limit is refused before a byte is read: no
    // upload staged to disk to be deleted. The size a client announces can
    // lie, so the limit still holds while reading (DefaultBodyLimit).
    let limits = &config.server.request_size;
    let body_limit = limits.whole_request_bytes();
    if let Some(len) = req
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        && len > body_limit
    {
        return Err(BodyRefusal::TooLarge(
            t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE).into_owned(),
        ));
    }

    if content_type.starts_with("multipart/form-data") {
        let multipart = Multipart::from_request(req, state).await.map_err(|_e| {
            BodyRefusal::Status(
                StatusCode::BAD_REQUEST,
                t(runique_i18n::keys::framework::forms::error::MULTIPART).into_owned(),
            )
        })?;

        let upload_dir = Path::new(&config.static_files.media_root);
        return parse_multipart_guarded(
            multipart,
            upload_dir,
            limits.uploaded_file_mb,
            limits.text_field_kb,
            upload_gate,
        )
        .await;
    }

    let bytes = body_in_memory(req.into_body(), limits.form_without_file_bytes()).await?;
    let mut parsed: StrVecMap = HashMap::new();
    if content_type.starts_with("application/x-www-form-urlencoded") {
        for (k, v) in form_urlencoded::parse(&bytes) {
            parsed
                .entry(k.into_owned())
                .or_default()
                .push(v.into_owned());
        }
    } else if content_type.starts_with("application/json") {
        parsed = single_values(serde_json::from_slice::<StrMap>(&bytes), |error| {
            crate::log::forms::json_not_read(error)
        });
    }
    Ok((parsed, None))
}

/// The whole body, up to `limit` bytes. Held to a limit of its own, not to
/// `DefaultBodyLimit`: that one is sized for multipart bodies streamed to
/// disk, this one is read into memory.
async fn body_in_memory(body: Body, limit: usize) -> Result<Bytes, BodyRefusal> {
    let read = http_body_util::Limited::new(body, limit).collect().await;
    match read {
        Ok(collected) => Ok(collected.to_bytes()),
        Err(e) if e.is::<http_body_util::LengthLimitError>() => Err(BodyRefusal::TooLarge(
            t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE).into_owned(),
        )),
        Err(_) => Err(BodyRefusal::Status(
            StatusCode::BAD_REQUEST,
            t(runique_i18n::keys::framework::forms::error::BODY).into_owned(),
        )),
    }
}

/// Data where each name comes once. What can't be read is given to
/// `tell`, which logs it, and gives no data.
fn single_values<E>(read: Result<StrMap, E>, tell: impl FnOnce(&E)) -> StrVecMap {
    read.inspect_err(tell)
        .unwrap_or_default()
        .into_iter()
        .map(|(k, v)| (k, vec![v]))
        .collect()
}
