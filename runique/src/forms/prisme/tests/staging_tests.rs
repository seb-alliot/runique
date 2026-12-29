use axum::{body::Body, extract::FromRequest, http::Request};

use super::*;
use axum::extract::Multipart;

use crate::{
    aliases::StrVecMap,
    forms::prisme::multipart::{parse_multipart, parse_multipart_guarded},
};

fn multipart_req(boundary: &str, field: &str, filename: &str, content: &str) -> Request<Body> {
    let body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"{f}\"; filename=\"{fn}\"\r\nContent-Type: application/octet-stream\r\n\r\n{c}\r\n--{b}--\r\n",
        b = boundary, f = field, fn = filename, c = content
    );
    Request::builder()
        .method("POST")
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap()
}

/// The upload must NOT be committed under the media_root during parsing:
/// it stays in staging (`.staging-*`), `finalize` will commit it later, after
/// CSRF + validation. Secures C1 (no served write before it's been checked).
#[tokio::test]
async fn parse_multipart_stages_file_without_eager_commit() {
    let media = crate::test_support::test_dir("rq_pm");

    let req = multipart_req("BNDRY", "avatar", "a.png", "HELLO");
    let mp = Multipart::from_request(req, &()).await.unwrap();

    let parsed = parse_multipart(mp, &media, 10, 64).await.unwrap();

    let path = parsed.get("avatar").expect("champ avatar")[0].clone();
    let p = Path::new(&path);

    assert!(
        path.contains(".staging"),
        "chemin doit pointer vers staging: {path}"
    );
    assert!(p.exists(), "fichier présent en staging");

    // No eager commit: the media_root root only holds the staging directory,
    // not the final file itself.
    let filename = p.file_name().unwrap();
    assert!(
        !media.join(filename).exists(),
        "aucun fichier commité en racine media_root"
    );

    let _ = std::fs::remove_dir_all(&media);
}

const SESSION: &str = "a3f1c2d4e5b60718293a4b5c6d7e8f90a3f1c2d4e5b60718293a4b5c6d7e8f90";
const OTHER: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Parses with the CSRF gate on; the media folder is removed afterwards.
/// Returns the result and whether anything was written under it.
async fn gated(parts: &[(&str, Option<&str>, &str)]) -> (Result<StrVecMap, u16>, bool) {
    let media = crate::test_support::test_dir("rq_gate");
    let mp = Multipart::from_request(crate::test_support::multipart_request(parts), &())
        .await
        .unwrap();
    let out = parse_multipart_guarded(mp, &media, 10, 64, Some(SESSION))
        .await
        .map(|(data, _staging)| data)
        .map_err(|r| {
            axum::response::IntoResponse::into_response(r)
                .status()
                .as_u16()
        });
    let written = std::fs::read_dir(&media).unwrap().next().is_some();
    let _ = std::fs::remove_dir_all(&media);
    (out, written)
}

#[tokio::test]
async fn a_file_is_written_only_after_a_valid_csrf_field() {
    let token = crate::security::csrf::mask_csrf_token(SESSION).unwrap();
    let (out, written) = gated(&[("csrf_token", None, &token), ("doc", Some("a.pdf"), "x")]).await;
    assert!(out.is_ok() && written, "token first: the file is staged");
}

#[tokio::test]
async fn a_file_before_the_csrf_field_is_refused_unwritten() {
    let token = crate::security::csrf::mask_csrf_token(SESSION).unwrap();
    let (out, written) = gated(&[
        ("doc", Some("a.html"), "<script>"),
        ("csrf_token", None, &token),
    ])
    .await;
    assert_eq!(out.err(), Some(403));
    assert!(!written, "nothing on disk");
}

#[tokio::test]
async fn a_wrong_or_missing_token_writes_nothing() {
    let other = crate::security::csrf::mask_csrf_token(OTHER).unwrap();
    for parts in [
        vec![
            ("csrf_token", None, other.as_str()),
            ("doc", Some("a.pdf"), "x"),
        ],
        vec![("title", None, "t"), ("doc", Some("a.pdf"), "x")],
    ] {
        let (out, written) = gated(&parts).await;
        assert_eq!(out.err(), Some(403));
        assert!(!written);
    }
}

#[tokio::test]
async fn without_files_the_gate_lets_the_form_through() {
    // No file: nothing to protect here, the token is checked by Prisme.
    let (out, written) = gated(&[("title", None, "t")]).await;
    assert!(out.is_ok() && !written);
}
