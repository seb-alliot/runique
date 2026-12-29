use axum::{
    Router,
    body::Body,
    extract::Multipart,
    http::{Request, StatusCode, header},
    response::IntoResponse,
    routing::post,
};
use tower::ServiceExt;

use super::parse_multipart;

// ── Handler de test ───────────────────────────────────────────────────────────

async fn multipart_handler(multipart: Multipart) -> impl IntoResponse {
    let upload_dir = std::env::temp_dir().join("runique_test_upload");
    match parse_multipart(multipart, &upload_dir, 100, 1024).await {
        Ok(data) => {
            // Returns the number of fields parsed from the body
            let count = data.len().to_string();
            (StatusCode::OK, count)
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "error".to_string()),
    }
}

fn multipart_app() -> Router {
    Router::new().route("/upload", post(multipart_handler))
}

// ── Helper: builds a text multipart request ──────────────────────

fn multipart_text_request(fields: &[(&str, &str)]) -> Request<Body> {
    let parts: Vec<_> = fields
        .iter()
        .map(|(name, value)| (*name, None, *value))
        .collect();
    crate::test_support::multipart_request(&parts)
}

// ── Tests — champs texte ─────────────────────────────────────────────────────

#[tokio::test]
async fn test_parse_multipart_champ_texte_simple() {
    let req = multipart_text_request(&[("nom", "alice")]);
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_parse_multipart_plusieurs_champs() {
    let req = multipart_text_request(&[("nom", "alice"), ("age", "30"), ("ville", "Paris")]);
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_parse_multipart_body_vide() {
    let boundary = "----boundary_empty";
    let body = format!("--{boundary}--\r\n");
    let req = Request::builder()
        .method("POST")
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap();
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

// ── Tests — file upload ─────────────────────────────────────────────────

fn multipart_file_request(field_name: &str, filename: &str, content: &str) -> Request<Body> {
    let boundary = "----fileboundary789";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"{field_name}\"; filename=\"{filename}\"\r\nContent-Type: text/plain\r\n\r\n{content}\r\n--{boundary}--\r\n"
    );
    Request::builder()
        .method("POST")
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn test_parse_multipart_upload_fichier() {
    let req = multipart_file_request("fichier", "test.txt", "contenu du fichier");
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_parse_multipart_upload_sans_extension() {
    let req = multipart_file_request("fichier", "noext", "données sans extension");
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_parse_multipart_mix_texte_et_fichier() {
    let boundary = "----mixboundary";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"nom\"\r\n\r\nbob\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"doc\"; filename=\"doc.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF-1.4\r\n\
             --{boundary}--\r\n"
    );
    let req = Request::builder()
        .method("POST")
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap();
    let resp = multipart_app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

// ── Written from cargo-mutants survivors (2026-10-08) ─────────────────────────

/// Parses a multipart request into a fresh `dir`, with 1 MB per file and 1 KB
/// per text field; returns the status.
async fn parse_into(dir: std::path::PathBuf, req: Request<Body>) -> StatusCode {
    let app = Router::new().route(
        "/upload",
        post(move |multipart: Multipart| {
            let dir = dir.clone();
            async move {
                match parse_multipart(multipart, &dir, 1, 1).await {
                    Ok(_) => StatusCode::OK,
                    Err(refusal) => refusal.into_response().status(),
                }
            }
        }),
    );
    app.oneshot(req).await.unwrap().status()
}

fn temp_upload_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("rq_parse_{}", uuid::Uuid::new_v4()))
}

/// Exactly at a limit is accepted; one byte over is refused (multipart.rs:108, 154).
#[tokio::test]
async fn upload_limits_take_the_limit_itself() {
    let dir = temp_upload_dir();
    let text = |n: usize| multipart_text_request(&[("bio", &"a".repeat(n))]);
    assert_eq!(parse_into(dir.clone(), text(1024)).await, StatusCode::OK);
    assert_eq!(
        parse_into(dir.clone(), text(1025)).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );

    let file = |n: usize| multipart_file_request("doc", "a.txt", &"b".repeat(n));
    assert_eq!(
        parse_into(dir.clone(), file(1024 * 1024)).await,
        StatusCode::OK
    );
    assert_eq!(
        parse_into(dir.clone(), file(1024 * 1024 + 1)).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn direct_multipart_file_remains_available_after_an_unrelated_parse() {
    use axum::extract::Multipart;

    let dir = temp_upload_dir();
    let upload_dir = dir.clone();
    let app = Router::new().route(
        "/upload",
        post(move |multipart: Multipart| {
            let upload_dir = upload_dir.clone();
            async move {
                let parsed = parse_multipart(multipart, &upload_dir, 1, 1)
                    .await
                    .expect("multipart parsed");
                parsed["doc"][0].clone()
            }
        }),
    );
    let response = app
        .oneshot(multipart_file_request("doc", "report.pdf", "%PDF-1.4"))
        .await
        .unwrap();
    let path = crate::test_support::response_text(response).await;

    assert!(
        std::path::Path::new(&path).exists(),
        "the returned upload exists"
    );
    assert_eq!(
        parse_into(dir.clone(), multipart_text_request(&[("note", "ok")])).await,
        StatusCode::OK
    );
    let still_exists = std::path::Path::new(&path).exists();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        still_exists,
        "an unrelated parse must not sweep a file path still owned by the direct caller"
    );
}

/// A parse removes every `.staging-*` directory no live process holds, however
/// recent it is. Any other folder stays (`sweep_stale_staging`).
#[tokio::test]
async fn stale_staging_folders_are_swept_and_nothing_else() {
    let dir = temp_upload_dir();
    let two_hours_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    for name in [".staging-old", ".staging-new", "kept-old"] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
    }
    for name in [".staging-old", "kept-old"] {
        let mut folder = std::fs::OpenOptions::new();
        folder.read(true);
        // Windows opens a directory with this flag only
        // (`FILE_FLAG_BACKUP_SEMANTICS`), and changes its times through a
        // handle opened for writing.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            folder.write(true).custom_flags(0x0200_0000);
        }
        folder
            .open(dir.join(name))
            .unwrap()
            .set_modified(two_hours_ago)
            .unwrap();
    }

    let status = parse_into(dir.clone(), multipart_text_request(&[("nom", "x")])).await;
    let (old, new, other) = (
        dir.join(".staging-old").exists(),
        dir.join(".staging-new").exists(),
        dir.join("kept-old").exists(),
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(status, StatusCode::OK);
    assert!(!old, "an unclaimed staging folder is removed");
    assert!(!new, "a fresh unclaimed staging folder is removed too");
    assert!(other, "anything that isn't staging is never touched");
}
