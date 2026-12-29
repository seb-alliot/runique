use std::{fs, path::Path};

use super::*;

use crate::forms::fields::{
    media::{is_valid_image_content, read_image_dimensions},
    upload::{FileSize, FileUploadConfig, cleanup_files, discard_staged_uploads, is_staged_upload},
};
use crate::{
    config::static_files::TestMedia,
    forms::{
        fields::MediaField,
        traits::{
            form_field::FormField,
            runique_form::{FormAccess, RuniqueForm},
        },
    },
    test_support::test_dir,
};

// ── is_staged_upload ───────────────────────────────────────────────────

#[tokio::test]
async fn only_a_file_directly_in_a_staging_dir_under_media_root_is_an_upload() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("a.png", b"x");
    assert!(is_staged_upload(&staged));

    let at_root = media.root.join("b.png");
    fs::write(&at_root, b"x").unwrap();
    assert!(
        !is_staged_upload(at_root.to_str().unwrap()),
        "in MEDIA_ROOT itself"
    );

    let other_dir = media.root.join("avatars");
    fs::create_dir_all(&other_dir).unwrap();
    fs::write(other_dir.join("c.png"), b"x").unwrap();
    assert!(
        !is_staged_upload(other_dir.join("c.png").to_str().unwrap()),
        "not a staging dir"
    );

    let outside = test_dir("elsewhere");
    let elsewhere = outside.join(".staging-x");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("d.png"), b"x").unwrap();
    assert!(
        !is_staged_upload(elsewhere.join("d.png").to_str().unwrap()),
        "staging dir outside MEDIA_ROOT"
    );

    let a_dir = media.staging.join("sub");
    fs::create_dir_all(&a_dir).unwrap();
    assert!(
        !is_staged_upload(a_dir.to_str().unwrap()),
        "a directory isn't a file"
    );
    assert!(!is_staged_upload(
        &media.staging.join("missing.png").to_string_lossy()
    ));
    let _ = fs::remove_dir_all(&outside);
}

#[tokio::test]
async fn an_upload_whose_size_cant_be_read_is_refused() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("gone.txt", b"1234");
    fs::remove_file(&staged).unwrap();

    let mut field = FileField::any("doc").max_size(FileSize::bytes(8));
    field.set_value(&staged);
    assert!(!field.validate().await, "vanished upload");
    assert!(field.base.value.is_empty(), "finalize must not see it");
    assert!(field.error().is_some());
}

fn encode_image(format: image::ImageFormat, w: u32, h: u32) -> Vec<u8> {
    let img =
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(w, h, image::Rgb([9, 8, 7])));
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, format).expect("encode");
    buf.into_inner()
}

/// `true` when a staged image passes `max_dimensions`. A refusal must drop
/// the value and the staged file, same as the other file checks.
async fn image_with_limit(name: &str, bytes: &[u8], max_w: u32, max_h: u32) -> bool {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged(name, bytes);
    let mut field = MediaField::image("photo").max_dimensions(max_w, max_h);
    field.set_value(&staged);
    let ok = field.validate().await;
    if !ok {
        assert!(field.base.value.is_empty(), "{name}");
        assert!(field.error().is_some(), "{name}");
        assert!(
            !Path::new(&staged).exists(),
            "{name}: the refused upload is removed"
        );
    }
    ok
}

#[tokio::test]
async fn a_dimension_limit_measures_every_format_the_crate_decodes() {
    for (format, name) in [
        (image::ImageFormat::Png, "a.png"),
        (image::ImageFormat::Jpeg, "a.jpg"),
        (image::ImageFormat::Gif, "a.gif"),
        (image::ImageFormat::WebP, "a.webp"),
    ] {
        let small = encode_image(format, 2, 2);
        assert!(
            image_with_limit(name, &small, 8, 8).await,
            "{name} within the limit"
        );
        let wide = encode_image(format, 8, 2);
        assert!(
            !image_with_limit(name, &wide, 4, 8).await,
            "{name} over the width"
        );
        let tall = encode_image(format, 2, 8);
        assert!(
            !image_with_limit(name, &tall, 8, 4).await,
            "{name} over the height"
        );
    }
}

#[tokio::test]
async fn a_dimension_limit_refuses_an_image_the_crate_cannot_measure() {
    let samples: &[(&str, &[u8])] = &[
        ("a.jpg", &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (
            "a.png",
            &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0],
        ),
        ("a.gif", b"GIF89a\0\0\0\0\0\0"),
        ("a.webp", b"RIFF\0\0\0\0WEBP"),
        ("a.avif", b"\0\0\0\x18ftypavif"),
        ("clip.avif", b"\0\0\0\x20ftypmp42"),
    ];
    for (name, bytes) in samples {
        assert!(
            !image_with_limit(name, bytes, 64, 64).await,
            "{name} skipped the limit"
        );
    }
}

#[tokio::test]
async fn a_path_already_stored_is_not_measured() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let _media = TestMedia::new();
    let mut field = FileField::any("doc").max_size(FileSize::bytes(8));
    field.set_value("plats/photo.txt");
    assert!(field.validate().await, "kept as is by finalize");
}

#[tokio::test]
async fn cleanup_removes_staged_uploads_only() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("rejected.png", b"x");
    let kept = media.root.join("kept.png");
    fs::write(&kept, b"x").unwrap();
    cleanup_files(&[staged.clone(), kept.to_string_lossy().into_owned()]).await;
    assert!(
        !Path::new(&staged).exists(),
        "the refused upload is removed"
    );
    assert!(kept.exists(), "anything else stays");
}

// ── is_valid_image_content ─────────────────────────────────────────────

async fn image(name: &str, bytes: &[u8]) -> bool {
    let dir = test_dir("img");
    let p = dir.join(name);
    fs::write(&p, bytes).unwrap();
    let ok = is_valid_image_content(&p.to_string_lossy()).await;
    let _ = fs::remove_dir_all(&dir);
    ok
}

#[tokio::test]
async fn each_image_format_is_recognised_by_its_magic_bytes() {
    assert!(
        image("a.jpg", &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0, 0, 0, 0, 0]).await,
        "jpeg"
    );
    assert!(
        image("a.png", &[0x89, 0x50, 0x4E, 0x47]).await,
        "png, exactly 4 bytes"
    );
    assert!(image("a.gif", b"GIF89a").await, "gif");
    assert!(
        image("a.webp", b"RIFF\0\0\0\0WEBP").await,
        "webp, exactly 12 bytes"
    );
    assert!(
        image("a.avif", b"\0\0\0\x18ftyp").await,
        "avif/heic, exactly 8 bytes"
    );
}

#[tokio::test]
async fn anything_else_is_not_an_image() {
    assert!(!image("a.png", &[0x89, 0x50, 0x4E]).await, "under 4 bytes");
    assert!(!image("a.png", b"hello world!").await, "text");
    assert!(
        !image("a.wav", b"RIFF\0\0\0\0WAVE").await,
        "RIFF but not WEBP"
    );
    assert!(
        !image("a.webp", b"XXXX\0\0\0\0WEBP").await,
        "WEBP without RIFF"
    );
    assert!(!image("a.mp4", b"\0\0\0\x18ftyq").await, "no ftyp box");
    assert!(
        !image("a.svg", &[0x89, 0x50, 0x4E, 0x47]).await,
        "svg never, whatever its bytes"
    );
    assert!(!image("empty.png", b"").await, "empty");
    assert!(
        !is_valid_image_content("/nonexistent/x.png").await,
        "unreadable"
    );
}

/// The byte check stops at `ftyp`. An MP4 carries the same box with another
/// brand. The `image` crate's own signature asks for `ftypavif`.
#[tokio::test]
async fn avif_byte_check_accepts_another_ftyp_brand() {
    let mp4 = b"\0\0\0\x20ftypmp42";
    assert!(
        image("clip.bin", mp4).await,
        "the check does not read the brand"
    );
    assert!(
        image::guess_format(mp4).is_err(),
        "the image crate refuses a brand other than avif"
    );
}

/// `photo_8x2.avif` was written by the encoder of `image`, `imagesize` reads
/// its header: no system library. A file without a readable size is refused, never let past the limit.
#[tokio::test]
async fn avif_roundtrip_is_measured_by_the_dimension_limit() {
    let bytes = include_bytes!("photo_8x2.avif").to_vec();
    assert!(
        bytes.windows(8).any(|w| w == b"ftypavif"),
        "the file carries the avif brand"
    );
    assert_eq!(
        image::guess_format(&bytes).expect("brand avif"),
        image::ImageFormat::Avif
    );

    let dir = test_dir("avif-read");
    let path = dir.join("photo.avif");
    fs::write(&path, &bytes).unwrap();
    let dims = read_image_dimensions(&path.to_string_lossy()).expect("avif size");
    assert_eq!(dims, (8, 2));
    let _ = fs::remove_dir_all(&dir);

    assert!(
        image_with_limit("photo.avif", &bytes, 8, 8).await,
        "within the limit"
    );
    assert!(
        !image_with_limit("photo.avif", &bytes, 4, 8).await,
        "over the width"
    );
    assert!(
        !image_with_limit("photo.avif", &bytes, 8, 1).await,
        "over the height"
    );
    assert!(
        !image_with_limit("bare.avif", b"\0\0\0\x18ftypavif", 8, 8).await,
        "a header without a size"
    );
    let cut = &bytes[..bytes.len().min(40)];
    assert!(
        !image_with_limit("cut.avif", cut, 8, 8).await,
        "a file cut before its size"
    );
}

// ── Sizes ──────────────────────────────────────────────────────────────

#[test]
fn file_sizes_in_bytes() {
    assert_eq!(FileSize::kb(3).as_bytes(), 3 * 1024);
    assert_eq!(FileSize::mb(3).as_bytes(), 3 * 1024 * 1024);
    assert_eq!(FileSize::gb(3).as_bytes(), 3 * 1024 * 1024 * 1024);
    assert_eq!(u64::from(FileSize::kb(2)), 2048);
}

#[test]
fn the_model_ceiling_bounds_form_overrides() {
    let mut field = FileField::any("doc").max_size(FileSize::mb(2));
    assert_eq!(field.model_max_size(), Some(2 * 1024 * 1024));
    let err = field.set_max_size_bounded(FileSize::mb(3)).unwrap_err();
    // The whole message: `contains("2.0")` also matches a size computed
    // wrong that merely ends with the same digit (2199023255552.0).
    assert_eq!(
        err,
        crate::translation::tf(
            runique_i18n::keys::framework::forms::error::MAX_SIZE_ABOVE_MODEL,
            &["3.0", "2.0"]
        )
    );
    field.set_max_size_bounded(FileSize::mb(1)).unwrap();
    assert_eq!(field.upload.upload_config.max_size, Some(1024 * 1024));
}

#[test]
fn cap_max_size_only_ever_lowers_the_limit() {
    let mut field = FileField::any("doc").max_size(FileSize::bytes(100));
    field.cap_max_size(200);
    assert_eq!(
        field.upload.upload_config.max_size,
        Some(100),
        "never raised"
    );
    field.cap_max_size(100);
    assert_eq!(field.upload.upload_config.max_size, Some(100));
    field.cap_max_size(50);
    assert_eq!(field.upload.upload_config.max_size, Some(50));
    let mut unbounded = FileField::any("doc");
    unbounded.upload.upload_config.max_size = None;
    unbounded.cap_max_size(70);
    assert_eq!(unbounded.upload.upload_config.max_size, Some(70));
}

#[tokio::test]
async fn an_upload_of_exactly_the_limit_is_accepted_one_byte_more_is_not() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = FileField::any("doc").max_size(FileSize::bytes(10));
    field.set_value(&media.staged("ok.txt", &[b'a'; 10]));
    assert!(field.validate().await);
    let mut field = FileField::any("doc").max_size(FileSize::bytes(10));
    field.set_value(&media.staged("big.txt", &[b'a'; 11]));
    assert!(!field.validate().await);
}

// ── Previous value and replaced files ─────────────────────────────────

#[test]
fn the_previous_value_is_kept_only_when_it_changes() {
    let mut field = FileField::any("doc");
    field.set_value("a.pdf");
    assert_eq!(field.upload.prev_value, None, "nothing before");
    field.set_value("a.pdf");
    assert_eq!(field.upload.prev_value, None, "same value");
    field.set_value("b.pdf");
    assert_eq!(field.upload.prev_value.as_deref(), Some("a.pdf"));
}

#[tokio::test]
async fn neither_a_replaced_nor_an_unchanged_file_is_deleted() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.pdf"), b"old").unwrap();
    let mut field = FileField::any("doc");
    field.set_value("old.pdf");
    field.set_value(&media.staged("new.pdf", b"new"));
    field.finalize().await.unwrap();
    assert!(
        media.root.join("old.pdf").exists(),
        "still present before save"
    );
    field.publish_uploads().await.unwrap();
    assert!(
        media.root.join("old.pdf").exists(),
        "still present before DB success"
    );
    assert!(media.root.join("new.pdf").exists());
    field.complete_uploads().await;
    assert!(
        media.root.join("old.pdf").exists(),
        "replaced: kept, removing it is the developer's call"
    );

    fs::write(media.root.join("same.pdf"), b"same").unwrap();
    let mut field = FileField::any("doc");
    field.set_value("same.pdf");
    field.upload.prev_value = Some("same.pdf".into());
    field.finalize().await.unwrap();
    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;
    assert!(
        media.root.join("same.pdf").exists(),
        "still referenced: kept"
    );
}

// ── Rendering ─────────────────────────────────────────────────────────

#[test]
fn render_tells_the_template_the_size_and_whether_several_files_are_allowed() {
    let mut tera = tera::Tera::default();
    tera.add_raw_template(
        "form.component.file",
        "{% component form.component.file(max_size_mb, multiple, is_image, max_files=0, ...rest) %}\
             {{ max_size_mb }}|{{ multiple }}|{{ is_image }}|{{ max_files }}\
             {% endcomponent %}",
    )
    .unwrap();
    let tera = std::sync::Arc::new(tera);
    let one = MediaField::image("pic").max_size(FileSize::bytes(1_572_864));
    assert_eq!(one.render(&tera).unwrap(), "1.5|false|true|0");
    let several = FileField::document("docs").max_files(3);
    assert_eq!(
        several.render(&tera).unwrap(),
        "10.0|true|false|3",
        "default 10 MB limit, several files"
    );
}

#[test]
fn upload_config_debug_shows_its_settings() {
    let shown = format!("{:?}", FileUploadConfig::default());
    assert!(
        shown.contains("FileUploadConfig") && shown.contains("max_size"),
        "{shown}"
    );
}

// ── A refused form drops what it staged ───────────────────────────────

#[derive(Clone)]
struct UploadForm {
    form: crate::forms::form::Forms,
}

impl crate::forms::traits::runique_form::FormAccess for UploadForm {
    fn register_fields(form: &mut crate::forms::form::Forms) {
        form.field(&FileField::any("doc"));
        form.field(&crate::forms::fields::BinaryField::new("blob"));
        form.field(&crate::forms::fields::TextField::text("title").required());
        form.field(&crate::forms::fields::TextField::text("note"));
    }
    crate::impl_form_access!();
}

impl crate::forms::traits::runique_form::RuniqueForm for UploadForm {}

fn upload_form() -> UploadForm {
    let mut form = crate::forms::Forms::new("t");
    UploadForm::register_fields(&mut form);
    UploadForm::from_form(form)
}

#[tokio::test]
async fn clearing_a_staged_upload_does_not_remember_it_as_the_old_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("a.txt", b"x");
    let mut field = FileField::any("doc");
    field.set_value(&staged);
    field.set_value("");
    assert!(
        field.upload.prev_value.is_none(),
        "a staging path is not a stored file"
    );
    field.set_value("plats/old.txt");
    field.set_value("plats/new.txt");
    assert_eq!(field.upload.prev_value.as_deref(), Some("plats/old.txt"));
}

#[tokio::test]
async fn a_form_that_was_not_submitted_leaves_the_staged_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("a.txt", b"hello");
    let mut form = upload_form();
    form.forms_mut()
        .field_mut("doc")
        .unwrap()
        .set_value(&staged);
    assert!(!form.is_valid().await);
    assert!(Path::new(&staged).exists(), "not a submission");
}

#[tokio::test]
async fn another_field_failing_removes_the_staged_uploads() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let doc = media.staged("hello.txt", b"hello");
    let blob = media.staged("blob.bin", b"xyz");
    let mut form = upload_form();
    let fields = form.forms_mut();
    fields.add_value("doc", &doc);
    fields.add_value("blob", &blob);
    fields.add_value("note", "a, b");
    assert!(!form.is_valid().await, "title is required and empty");
    assert!(!Path::new(&doc).exists(), "the file upload is gone");
    assert!(!Path::new(&blob).exists(), "the binary upload is gone");
    assert!(form.forms().fields().get("doc").unwrap().value().is_empty());
    assert!(
        form.forms()
            .fields()
            .get("blob")
            .unwrap()
            .value()
            .is_empty()
    );
    assert_eq!(form.forms().fields().get("note").unwrap().value(), "a, b");
}

#[tokio::test]
async fn discarding_leaves_a_binary_value_that_is_not_a_staged_upload() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("blob.bin", b"xyz");
    let mut form = upload_form();
    let forms = form.forms_mut();
    forms
        .field_mut("blob")
        .unwrap()
        .set_value("stored/blob.bin");
    discard_staged_uploads(forms).await;
    assert_eq!(
        forms.fields().get("blob").unwrap().value(),
        "stored/blob.bin"
    );

    forms.field_mut("blob").unwrap().set_value(&staged);
    discard_staged_uploads(forms).await;
    assert!(forms.fields().get("blob").unwrap().value().is_empty());
    assert!(!Path::new(&staged).exists());
}

#[tokio::test]
async fn an_invalid_token_removes_the_staged_uploads() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let doc = media.staged("hello.txt", b"hello");
    let mut form = upload_form();
    let fields = form.forms_mut();
    fields.force_invalid = true;
    fields.add_value("doc", &doc);
    fields.add_value("title", "ok");
    fields.add_value("note", "a, b");
    assert!(!form.is_valid().await);
    assert!(!Path::new(&doc).exists());
    assert!(form.forms().fields().get("doc").unwrap().value().is_empty());
    assert_eq!(form.forms().fields().get("note").unwrap().value(), "a, b");
    assert_eq!(form.forms().fields().get("title").unwrap().value(), "ok");
}

#[tokio::test]
async fn an_accepted_upload_survives_the_request_dropping_its_staging_dir() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let doc = media.staged("hello.txt", b"hello");
    let blob = media.staged("blob.bin", b"xyz");
    let mut form = upload_form();
    let fields = form.forms_mut();
    fields.add_value("doc", &doc);
    fields.add_value("blob", &blob);
    fields.add_value("title", "ok");
    fields.add_value("note", "a, b");
    assert!(form.is_valid().await, "the form validates");
    form.forms_mut().publish_uploads().await.unwrap();
    form.forms_mut().complete_uploads().await;
    let stored = form.forms().fields().get("doc").unwrap().value();
    assert_eq!(stored, "hello.txt");
    assert_eq!(fs::read(media.root.join("hello.txt")).unwrap(), b"hello");
    assert!(!Path::new(&doc).exists(), "published out of staging");
    {
        let mut lease = crate::forms::prisme::staging::Lease::claim(media.staging.clone());
        let _ = lease.lock_dir();
        let _guard =
            std::sync::Arc::new(crate::forms::prisme::staging::StagingDir::from_lease(lease));
    }
    assert!(
        !media.staging.exists(),
        "the empty directory goes with the request"
    );
    assert_eq!(fs::read(media.root.join("hello.txt")).unwrap(), b"hello");
    assert_eq!(form.forms().fields().get("note").unwrap().value(), "a, b");
}

// ── Messages never show the server's folders ───────────────────────────

/// A refused upload's message gives the reason only: no staging path
/// (`MEDIA_ROOT` and the folders above it stay off the visitor's page),
/// and no file name either: the stored name is a random UUID.
#[tokio::test]
async fn a_refused_upload_message_never_shows_the_server_path() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let root = media.root.to_string_lossy().into_owned();

    let check = |error: Option<&String>, name: &str| {
        let error = error.expect("refused").clone();
        assert!(!error.contains(&root), "no MEDIA_ROOT: {error}");
        assert!(!error.contains(".staging-"), "no staging folder: {error}");
        assert!(
            !error.contains(name),
            "the reason only, no file name: {error}"
        );
    };

    // Content refused (not a video).
    let mut video = MediaField::video("clip");
    video.set_value(&media.staged("clip.mp4", b"not a video"));
    assert!(!video.validate().await);
    check(video.error(), "clip.mp4");

    // Size refused: a generic message, no name and no path at all.
    let mut doc = FileField::any("doc").max_size(FileSize::bytes(4));
    doc.set_value(&media.staged("big.txt", b"too long"));
    assert!(!doc.validate().await);
    let error = doc.error().expect("refused").clone();
    assert!(!error.contains(&root), "no MEDIA_ROOT: {error}");
    assert!(!error.contains(".staging-"), "no staging folder: {error}");
    assert!(!error.contains("big.txt"), "no file name: {error}");

    // Extension refused.
    let mut pdf = FileField::document("cv");
    pdf.set_value(&media.staged("cv.exe", b"MZ"));
    assert!(!pdf.validate().await);
    check(pdf.error(), "cv.exe");
}
