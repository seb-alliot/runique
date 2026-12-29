use std::fs;

use super::*;

#[test]
fn cap_max_size_only_ever_lowers_the_limit() {
    let mut field = BinaryField::new("blob").max_size(100);
    field.cap_max_size(200);
    assert_eq!(field.max_size, Some(100));
    field.cap_max_size(100);
    assert_eq!(field.max_size, Some(100));
    field.cap_max_size(40);
    assert_eq!(field.max_size, Some(40));
    let mut unbounded = BinaryField::new("blob");
    unbounded.cap_max_size(70);
    assert_eq!(unbounded.max_size, Some(70));
}

#[tokio::test]
async fn an_upload_of_exactly_the_limit_is_accepted() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let root = std::env::temp_dir().join(format!("rq_bin_{}", uuid::Uuid::new_v4()));
    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    unsafe { std::env::set_var("MEDIA_ROOT", root.to_str().unwrap()) };

    let exact = staging.join("exact.bin");
    fs::write(&exact, [7u8; 8]).unwrap();
    let mut field = BinaryField::new("thumb").max_size(8);
    field.set_value(&exact.to_string_lossy());
    assert!(field.validate().await, "8 bytes in an 8-byte column");

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn an_upload_that_is_no_longer_recognised_is_refused_not_skipped() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let root = std::env::temp_dir().join(format!("rq_bin_{}", uuid::Uuid::new_v4()));
    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    unsafe { std::env::set_var("MEDIA_ROOT", root.to_str().unwrap()) };

    // Outside the staging folders: the limit can't be checked.
    let outside = root.join("outside.bin");
    fs::write(&outside, [7u8; 20]).unwrap();
    let mut field = BinaryField::new("thumb").max_size(8);
    field.set_value(&outside.to_string_lossy());
    assert!(!field.validate().await, "not a staged upload");
    assert!(field.base.value.is_empty(), "finalize must not read it");

    // Staged, then gone before validation.
    let gone = staging.join("gone.bin");
    fs::write(&gone, [7u8; 4]).unwrap();
    let mut field = BinaryField::new("thumb").max_size(8);
    field.set_value(&gone.to_string_lossy());
    fs::remove_file(&gone).unwrap();
    assert!(!field.validate().await, "vanished upload");

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn no_upload_on_an_optional_field_is_valid() {
    let mut field = BinaryField::new("thumb").max_size(8);
    assert!(field.validate().await);
    let mut required = BinaryField::new("thumb").required();
    assert!(!required.validate().await);
}

#[test]
fn render_gives_the_limit_and_never_the_bytes() {
    let mut tera = tera::Tera::default();
    tera.add_raw_template(
        "form.component.file",
        "{% component form.component.file(max_size_mb, field, is_file, ...rest) %}\
             {{ max_size_mb }}|{{ field.value }}|{{ is_file }}\
             {% endcomponent %}",
    )
    .unwrap();
    let mut field = BinaryField::new("blob").max_size(1_572_864);
    field.set_value("c2VjcmV0");
    assert_eq!(
        field.render(&std::sync::Arc::new(tera)).unwrap(),
        "1.5||true"
    );
}
