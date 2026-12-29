use axum::{
    Router,
    body::Body,
    extract::Multipart,
    http::{Method, Request},
    routing::post,
};
use tower::ServiceExt;

use crate::{
    forms::{Forms, prisme::multipart::parse_multipart, traits::runique_form::FormAccess},
    test_support::{multipart_request, response_text},
};

// `model!` also writes `Doc::objects`, which these tests don't use.
#[allow(dead_code)]
mod docs {
    use runique::prelude::*;

    model! {
        Doc,
        table: "docs",
        pk: id => i32,
        {
            thumb: var_binary [nullable, max_length: 8],
            body: blob [nullable],
        }
    }
}

mod users_ext {
    use runique::prelude::*;

    extend! {
        table: "eihwaz_users",
        fields: {
            signature: blob [nullable],
        }
    }
}

/// Stages the request's uploads like Prisme, runs the `Doc` admin form, and
/// returns the entity's bytes (`thumb`, `body`), or `invalid`.
async fn handler(multipart: Multipart) -> String {
    let media = std::env::var("MEDIA_ROOT").expect("MEDIA_ROOT");
    let parsed = parse_multipart(multipart, std::path::Path::new(&media), 10, 64)
        .await
        .expect("multipart");
    let data = parsed.into_iter().map(|(k, v)| (k, v.join(","))).collect();
    let mut form = Forms::new("csrf");
    docs::DocModelForm::register_fields(&mut form);
    form.fill(&data, Method::POST);
    if !form.is_valid().await.unwrap_or(false) {
        return "invalid".into();
    }
    form.finalize().await.expect("finalize");
    let values = form
        .fields()
        .iter()
        .map(|(k, f)| (k.clone(), f.value().to_string()))
        .collect();
    let model = match docs::admin_from_form(&values, None) {
        Ok(model) => model,
        Err(e) => return format!("error: {e}"),
    };
    let text = |value: runique::sea_orm::ActiveValue<Option<Vec<u8>>>| match value {
        runique::sea_orm::ActiveValue::Set(bytes) => {
            String::from_utf8_lossy(&bytes.unwrap_or_default()).into_owned()
        }
        _ => "unset".to_string(),
    };
    format!("{}|{}", text(model.thumb.clone()), text(model.body.clone()))
}

async fn send(req: Request<Body>) -> String {
    let app = Router::new().route("/upload", post(handler));
    response_text(app.oneshot(req).await.expect("response")).await
}

fn with_media<T>(run: impl FnOnce(&std::path::Path) -> T) -> T {
    let media = crate::test_support::test_dir("rq_bin");
    set_env("MEDIA_ROOT", media.to_str().unwrap());
    let out = run(&media);
    crate::config::static_files::restore_media_root();
    out
}

#[tokio::test]
async fn uploaded_bytes_reach_the_entity() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = with_media(|m| m.to_path_buf());
    set_env("MEDIA_ROOT", media.to_str().unwrap());
    let out = send(multipart_request(&[
        ("thumb", Some("t.bin"), "ABC"),
        ("body", Some("b.bin"), "hello blob"),
    ]))
    .await;
    crate::config::static_files::restore_media_root();
    assert_eq!(out, "ABC|hello blob");
    // Windows locks a `.lock` file inside the staging folder, where Unix
    // locks the folder itself: it is no upload.
    let leftovers: Vec<_> = walk(&media)
        .into_iter()
        .filter(|path| !(cfg!(windows) && path.ends_with(".lock")))
        .collect();
    assert!(
        leftovers.is_empty(),
        "staged uploads removed: {leftovers:?}"
    );
    let _ = std::fs::remove_dir_all(&media);
}

#[tokio::test]
async fn an_upload_longer_than_the_column_is_refused() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = with_media(|m| m.to_path_buf());
    set_env("MEDIA_ROOT", media.to_str().unwrap());
    let out = send(multipart_request(&[("thumb", Some("t.bin"), "123456789")])).await;
    crate::config::static_files::restore_media_root();
    assert_eq!(out, "invalid", "var_binary [max_length: 8] holds 8 bytes");
    let _ = std::fs::remove_dir_all(&media);
}

#[tokio::test]
async fn a_path_sent_as_text_is_never_read() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = with_media(|m| m.to_path_buf());
    set_env("MEDIA_ROOT", media.to_str().unwrap());
    let secret = std::env::temp_dir().join(format!("rq_secret_{}", uuid::Uuid::new_v4()));
    std::fs::write(&secret, b"TOP SECRET").unwrap();
    let out = send(multipart_request(&[(
        "body",
        None,
        secret.to_str().unwrap(),
    )]))
    .await;
    crate::config::static_files::restore_media_root();
    assert_eq!(out, "unset|unset", "nothing read, nothing written");
    assert!(secret.exists());
    let _ = std::fs::remove_file(&secret);
    let _ = std::fs::remove_dir_all(&media);
}

#[test]
fn schema_and_extend_forms_get_a_binary_field() {
    let mut form = Forms::new("csrf");
    docs::schema().fill_form(&mut form, None, None);
    assert_eq!(form.fields()["body"].field_type(), "binary");

    let mut form = Forms::new("csrf");
    users_ext::EihwazUsersModelForm::register_fields(&mut form);
    assert_eq!(form.fields()["signature"].field_type(), "binary");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

fn set_env(key: &str, val: &str) {
    // SAFETY: the tests touching MEDIA_ROOT hold `MEDIA_ENV_LOCK`.
    unsafe { std::env::set_var(key, val) }
}
