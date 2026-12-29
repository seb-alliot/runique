use axum::{Router, body::Body, extract::Multipart, http::Request, routing::post};
use tower::ServiceExt;

use super::parse_multipart;
use crate::{
    forms::{Forms, fields::FileField},
    test_support::{multipart_request, response_text},
};

/// Stages the request's files the way Prisme does, then runs a form with
/// one `doc` file field; answers with the value the field ends up with.
async fn handler(multipart: Multipart) -> String {
    let media = std::env::var("MEDIA_ROOT").expect("MEDIA_ROOT set by the test");
    let parsed = parse_multipart(multipart, std::path::Path::new(&media), 10, 64)
        .await
        .expect("multipart parsed");
    let data = parsed.into_iter().map(|(k, v)| (k, v.join(","))).collect();
    let mut form = Forms::new("csrf");
    form.field(&FileField::document("doc"));
    form.fill(&data, axum::http::Method::POST);
    if !form.is_valid().await.unwrap_or(false) {
        return "invalid".into();
    }
    form.finalize().await.expect("finalize");
    form.publish_uploads().await.expect("publish");
    form.complete_uploads().await;
    form.fields()["doc"].value().to_string()
}

async fn send(req: Request<Body>) -> String {
    let app = Router::new().route("/upload", post(handler));
    response_text(app.oneshot(req).await.expect("response")).await
}

fn media_root() -> std::path::PathBuf {
    let media = crate::test_support::test_dir("rq_media");
    set_env("MEDIA_ROOT", media.to_str().unwrap());
    media
}

#[tokio::test]
async fn a_real_upload_is_committed_to_media_root() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = media_root();
    let value = send(multipart_request(&[(
        "doc",
        Some("report.pdf"),
        "%PDF-1.4",
    )]))
    .await;
    // Staging renames the upload (random name, extension kept).
    assert!(value.ends_with(".pdf") && !value.contains('/'), "{value}");
    assert!(media.join(&value).exists(), "committed under MEDIA_ROOT");
    crate::config::static_files::restore_media_root();
    let _ = std::fs::remove_dir_all(&media);
}

#[tokio::test]
async fn a_path_sent_as_text_is_ignored() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = media_root();
    let outside = crate::test_support::test_dir("rq_out");
    let victim = outside.join("secret.pdf");
    std::fs::write(&victim, b"server file").unwrap();
    let path = victim.display().to_string();

    // Alone, then next to a real upload under the same name.
    let alone = send(multipart_request(&[("doc", None, &path)])).await;
    let mixed = send(multipart_request(&[
        ("doc", Some("report.pdf"), "%PDF-1.4"),
        ("doc", None, &path),
    ]))
    .await;

    assert_eq!(alone, "", "no upload, nothing kept");
    assert_eq!(mixed, "", "one path that isn't an upload rejects the value");
    assert!(victim.exists(), "the server file is untouched");
    assert!(
        !media.join("secret.pdf").exists(),
        "and never moved into media"
    );
    crate::config::static_files::restore_media_root();
    let _ = std::fs::remove_dir_all(&media);
    let _ = std::fs::remove_dir_all(&outside);
}

/// Parses like Prisme, then fills a form whose `title` is a text field.
async fn text_title(multipart: Multipart) -> String {
    let media = std::env::var("MEDIA_ROOT").expect("MEDIA_ROOT set by the test");
    let parsed = parse_multipart(multipart, std::path::Path::new(&media), 10, 64)
        .await
        .expect("multipart parsed");
    let data = parsed.into_iter().map(|(k, v)| (k, v.join(","))).collect();
    let mut form = Forms::new("csrf");
    form.field(&crate::forms::fields::TextField::text("title"));
    form.fill(&data, axum::http::Method::POST);
    form.fields()["title"].value().to_string()
}

// A file part sent under a text field's name: the field must not take the
// staged path as its value, or a re-rendered form shows where the upload
// waits (and the file was reachable there).
#[tokio::test]
async fn a_text_field_never_shows_a_staged_path() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = media_root();
    let app = Router::new().route("/upload", post(text_title));
    let mut values = Vec::new();
    for req in [
        multipart_request(&[("title", Some("page.html"), "<script>")]),
        multipart_request(&[("title", None, "Bonjour")]),
    ] {
        let resp = app.clone().oneshot(req).await.expect("response");
        values.push(response_text(resp).await);
    }
    let (file, text) = (values[0].clone(), values[1].clone());

    assert_eq!(file, "", "the staged path is dropped");
    assert_eq!(text, "Bonjour", "a text value still is taken");
    crate::config::static_files::restore_media_root();
    let _ = std::fs::remove_dir_all(&media);
}

#[tokio::test]
async fn upload_to_cannot_escape_media_root() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    use crate::forms::traits::form_field::FormField;

    let media = media_root();
    let escaped_name = format!("{}_escaped", media.file_name().unwrap().to_string_lossy());
    let escaped_dir = media.parent().unwrap().join(&escaped_name);
    let staged_dir = media.join(".staging-upload-to-guard");
    std::fs::create_dir_all(&staged_dir).unwrap();
    let staged_file = staged_dir.join("report.pdf");
    std::fs::write(&staged_file, b"%PDF-1.4").unwrap();

    let mut field = FileField::document("doc").upload_to(format!("../{escaped_name}"));
    field.set_value(staged_file.to_string_lossy().to_string().as_ref());
    let result = field.finalize().await;
    let staged_remains = staged_file.exists();
    let escaped_file_exists = escaped_dir.join("report.pdf").exists();

    let _ = std::fs::remove_dir_all(&media);
    let _ = std::fs::remove_dir_all(&escaped_dir);
    crate::config::static_files::restore_media_root();

    assert!(
        result.is_err(),
        "an upload destination outside MEDIA_ROOT is refused"
    );
    assert!(
        staged_remains,
        "the staged upload is not moved outside the root"
    );
    assert!(!escaped_file_exists);
}

fn set_env(key: &str, val: &str) {
    // SAFETY: the tests touching MEDIA_ROOT hold `MEDIA_ENV_LOCK`.
    unsafe { std::env::set_var(key, val) }
}
