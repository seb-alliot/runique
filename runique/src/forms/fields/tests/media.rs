use std::fs;

use super::*;
use std::path::Path;

use crate::config::static_files::{MEDIA_ENV_LOCK, TestMedia};
use crate::forms::{
    fields::upload::{FileSize, file_too_large, size::max_size_hint},
    traits::form_field::FormField,
};

const MP3_ID3: &[u8] = b"ID3\x04\x00\x00\x00\x00\x00\x00\x00\x00";
const MP3_FRAME: &[u8] = &[0xFF, 0xFB, 0x90, 0x64, 0, 0, 0, 0, 0, 0, 0, 0];
const OGG: &[u8] = b"OggS\x00\x02\x00\x00\x00\x00\x00\x00";
const WAV: &[u8] = b"RIFF\x24\x00\x00\x00WAVE";
const FLAC: &[u8] = b"fLaC\x00\x00\x00\x22\x00\x00\x00\x00";
const MP4: &[u8] = b"\x00\x00\x00\x18ftypisom";
const WEBM: &[u8] = &[0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x86, 0x81, 1, 0, 0, 0];
const PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
const TEXT: &[u8] = b"just some text, not media";

#[tokio::test]
async fn each_audio_and_video_container_is_recognised_by_its_signature() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    for (name, bytes) in [
        ("a.mp3", MP3_ID3),
        ("b.mp3", MP3_FRAME),
        ("c.ogg", OGG),
        ("d.wav", WAV),
        ("e.flac", FLAC),
        ("f.m4a", MP4),
    ] {
        let path = media.staged(name, bytes);
        assert!(
            has_audio_or_video_signature(&path, MediaType::Audio).await,
            "audio {name}"
        );
    }
    for (name, bytes) in [("a.mp4", MP4), ("b.webm", WEBM), ("c.ogv", OGG)] {
        let path = media.staged(name, bytes);
        assert!(
            has_audio_or_video_signature(&path, MediaType::Video).await,
            "video {name}"
        );
    }
}

#[tokio::test]
async fn a_file_without_the_signature_of_its_kind_is_not_recognised() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    for (name, bytes) in [("a.mp3", TEXT), ("b.mp3", PNG), ("c.mp3", WEBM)] {
        let path = media.staged(name, bytes);
        assert!(
            !has_audio_or_video_signature(&path, MediaType::Audio).await,
            "audio {name}"
        );
    }
    for (name, bytes) in [
        ("a.mp4", TEXT),
        ("b.mp4", PNG),
        ("c.mp4", WAV),
        ("d.mp4", MP3_ID3),
    ] {
        let path = media.staged(name, bytes);
        assert!(
            !has_audio_or_video_signature(&path, MediaType::Video).await,
            "video {name}"
        );
    }
    let short = media.staged("short.mp3", b"ID");
    assert!(
        !has_audio_or_video_signature(&short, MediaType::Audio).await,
        "too short"
    );
    assert!(!has_audio_or_video_signature("/nonexistent/x.mp3", MediaType::Audio).await);
}

#[tokio::test]
async fn an_audio_field_accepts_a_real_file_and_refuses_a_renamed_one() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();

    let mut field = MediaField::audio("podcast");
    field.set_value(&media.staged("ok.mp3", MP3_ID3));
    assert!(field.validate().await, "{:?}", field.error());

    let renamed = media.staged("fake.mp3", TEXT);
    let mut field = MediaField::audio("podcast");
    field.set_value(&renamed);
    assert!(!field.validate().await);
    assert_eq!(
        field.error(),
        Some(&t(runique_i18n::keys::framework::forms::error::FILE_INVALID_AUDIO).into_owned()),
        "the reason only: no name, no staging path"
    );
    assert_eq!(field.value(), "", "the refused value is cleared");
    assert!(
        !Path::new(&renamed).exists(),
        "the refused upload is removed"
    );
}

#[tokio::test]
async fn a_video_field_accepts_a_real_file_and_refuses_audio() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();

    let mut field = MediaField::video("trailer");
    field.set_value(&media.staged("ok.webm", WEBM));
    assert!(field.validate().await, "{:?}", field.error());

    let audio = media.staged("song.mp4", MP3_ID3);
    let mut field = MediaField::video("trailer");
    field.set_value(&audio);
    assert!(!field.validate().await);
    assert_eq!(
        field.error(),
        Some(&t(runique_i18n::keys::framework::forms::error::FILE_INVALID_VIDEO).into_owned()),
        "the reason only: no name, no staging path"
    );
}

#[tokio::test]
async fn each_kind_keeps_to_its_own_extensions() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();

    let mut field = MediaField::video("trailer");
    field.set_value(&media.staged("song.mp3", MP3_ID3));
    assert!(!field.validate().await, "an .mp3 is not a video extension");

    let mut field = MediaField::audio("podcast");
    field.set_value(&media.staged("clip.mp4", MP4));
    assert!(!field.validate().await, "an .mp4 is not an audio extension");

    let mut field = MediaField::audio("podcast");
    field.set_value(&media.staged("clip.m4a", MP4));
    assert!(field.validate().await, "an .m4a is: {:?}", field.error());
}

// Written from cargo-mutants survivors: `MediaField` delegates its upload to
// `Upload`, and these delegations were only tested through `FileField`.

/// `set_value` then `validate`, as a real submission does, then `finalize`.
async fn finalized(field: &mut MediaField, staged: &str) {
    field.set_value(staged);
    assert!(field.validate().await, "{:?}", field.error());
    field.finalize().await.unwrap();
}

#[tokio::test]
async fn publishing_moves_the_file_of_a_media_field_out_of_staging() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("ep.mp3", MP3_ID3);
    let mut field = MediaField::audio("podcast");

    finalized(&mut field, &staged).await;
    assert_eq!(field.value(), "ep.mp3", "finalize stores the relative path");
    assert!(Path::new(&staged).exists(), "not moved before the write");
    assert!(!media.root.join("ep.mp3").exists());

    field.publish_uploads().await.unwrap();
    assert!(media.root.join("ep.mp3").exists());
    assert!(!Path::new(&staged).exists());
}

#[tokio::test]
async fn rolling_back_takes_the_file_of_a_media_field_back_and_restores_the_value() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast");
    field.set_value("old.mp3");

    finalized(&mut field, &media.staged("new.mp3", MP3_ID3)).await;
    field.publish_uploads().await.unwrap();
    assert!(media.root.join("new.mp3").exists());

    field.rollback_uploads().await;
    assert!(!media.root.join("new.mp3").exists(), "taken back");
    assert!(media.root.join("old.mp3").exists(), "the old file stays");
    assert_eq!(field.value(), "old.mp3");
}

#[tokio::test]
async fn a_completed_upload_of_a_media_field_is_no_longer_taken_back() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast");

    finalized(&mut field, &media.staged("kept.mp3", MP3_ID3)).await;
    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    field.rollback_uploads().await;
    assert!(media.root.join("kept.mp3").exists());
    assert_eq!(field.value(), "kept.mp3");
}

#[tokio::test]
async fn a_media_field_only_takes_a_submitted_value_that_is_a_staged_upload() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("ep.mp3", MP3_ID3);

    let mut field = MediaField::audio("podcast");
    field.set_submitted_value(&staged);
    assert_eq!(field.value(), staged);

    let mut field = MediaField::audio("podcast");
    field.set_submitted_value("/etc/passwd");
    assert_eq!(field.value(), "", "a path sent as text is ignored");
}

#[test]
fn a_media_field_gives_its_path_as_its_column_value() {
    let mut field = MediaField::audio("podcast");
    assert_eq!(field.to_value(), Ok(None), "empty");
    field.base.value = "ep.mp3".to_string();
    assert_eq!(field.to_value(), Ok(Some(sea_orm::Value::from("ep.mp3"))));
}

/// Under 1 MB, one decimal of MB would round a small limit to 0.0.
#[test]
fn a_size_limit_is_written_in_the_unit_that_suits_it() {
    use runique_i18n::keys::framework::forms::{error, hint};
    for (bytes, hint, error, size) in [
        (8, hint::SIZE_MAX_BYTES, error::FILE_TOO_LARGE_BYTES, "8"),
        (
            1023,
            hint::SIZE_MAX_BYTES,
            error::FILE_TOO_LARGE_BYTES,
            "1023",
        ),
        (1024, hint::SIZE_MAX_KB, error::FILE_TOO_LARGE_KB, "1.0"),
        (
            300 * 1024,
            hint::SIZE_MAX_KB,
            error::FILE_TOO_LARGE_KB,
            "300.0",
        ),
        (1_048_576, hint::SIZE_MAX, error::FILE_TOO_LARGE, "1.0"),
        (1_572_864, hint::SIZE_MAX, error::FILE_TOO_LARGE, "1.5"),
    ] {
        assert_eq!(max_size_hint(bytes), tf(hint, &[size]), "{bytes}");
        assert_eq!(file_too_large(bytes), tf(error, &[size]), "{bytes}");
    }
}

#[tokio::test]
async fn an_upload_over_a_very_small_limit_is_told_the_limit_in_bytes() {
    use crate::forms::fields::{BinaryField, FileField};
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let expected = tf(
        runique_i18n::keys::framework::forms::error::FILE_TOO_LARGE_BYTES,
        &[8],
    );

    let mut file = FileField::any("doc").max_size(FileSize::bytes(8));
    file.set_value(&media.staged("file.txt", b"123456789"));
    assert!(!file.validate().await);
    assert_eq!(file.error(), Some(&expected));

    let mut binary = BinaryField::new("thumb").max_size(8);
    binary.set_value(&media.staged("binary.txt", b"123456789"));
    assert!(!binary.validate().await);
    assert_eq!(binary.error(), Some(&expected));
}

#[test]
fn a_media_field_applies_the_size_cap_it_is_given() {
    let mut field = MediaField::video("clip");
    FormField::cap_max_size(&mut field, 100);
    assert_eq!(field.upload.upload_config.max_size, Some(100));
    FormField::cap_max_size(&mut field, 200);
    assert_eq!(
        field.upload.upload_config.max_size,
        Some(100),
        "a cap never raises the limit"
    );
}

#[test]
fn only_more_than_one_file_makes_the_input_multiple() {
    for (count, multiple) in [(0, false), (1, false), (2, true)] {
        let field = MediaField::image("photo").max_files(count);
        assert_eq!(
            field.base.html_attributes.contains_key("multiple"),
            multiple,
            "{count}"
        );
    }
}

#[test]
fn the_template_learns_whether_several_files_are_allowed() {
    let mut tera = tera::Tera::default();
    tera.add_raw_template(
        "form.component.file",
        "{% component form.component.file(multiple, ...rest) %}{{ multiple }}{% endcomponent %}",
    )
    .unwrap();
    let tera = std::sync::Arc::new(tera);
    for (field, multiple) in [
        (MediaField::image("photo"), "false"),
        (MediaField::image("photo").max_files(1), "false"),
        (MediaField::image("photo").max_files(2), "true"),
    ] {
        assert_eq!(field.render(&tera).unwrap(), multiple);
    }
}

/// One limit alone is enough to measure the image: a `max_width` without
/// `max_height`, or the reverse, must not skip the check.
#[tokio::test]
async fn a_single_dimension_limit_is_enforced() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let photo = |name: &str| {
        let path = media.staging.join(name);
        image::RgbImage::new(8, 2).save(&path).unwrap();
        path.to_string_lossy().into_owned()
    };
    let checked = async |name: &str, width: Option<u32>, height: Option<u32>| {
        let mut field = MediaField::image("photo");
        field.max_width = width;
        field.max_height = height;
        field.set_value(&photo(name));
        field.validate().await
    };

    assert!(!checked("wide.png", Some(4), None).await, "too wide");
    assert!(!checked("tall.png", None, Some(1)).await, "too tall");
    assert!(
        checked("w_ok.png", Some(8), None).await,
        "width at the limit"
    );
    assert!(
        checked("h_ok.png", None, Some(2)).await,
        "height at the limit"
    );
}

#[tokio::test]
async fn a_signature_needs_every_one_of_its_bytes() {
    const FRAME_LOW: &[u8] = &[0xFF, 0x00, 0, 0];
    const FRAME_HIGH: &[u8] = &[0x00, 0xE0, 0, 0];
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let cases: [(&str, &[u8], bool); 6] = [
        ("three.mp3", b"ID3", false),
        ("four.ogg", b"OggS", true),
        ("frame_low.mp3", FRAME_LOW, false),
        ("frame_high.mp3", FRAME_HIGH, false),
        ("riff_avi.wav", b"RIFF\x24\x00\x00\x00AVI ", false),
        ("no_riff.wav", b"JUNK\x24\x00\x00\x00WAVE", false),
    ];
    for (name, bytes, accepted) in cases {
        let path = media.staged(name, bytes);
        assert_eq!(
            has_audio_or_video_signature(&path, MediaType::Audio).await,
            accepted,
            "{name}"
        );
    }
}

#[test]
fn each_kind_starts_from_its_own_extension_list() {
    let exts = |f: MediaField| f.upload.allowed_extensions.extensions;
    assert!(exts(MediaField::audio("a")).contains(&"mp3".to_string()));
    assert!(!exts(MediaField::audio("a")).contains(&"mp4".to_string()));
    assert!(exts(MediaField::video("v")).contains(&"webm".to_string()));
    assert!(!exts(MediaField::video("v")).contains(&"mp3".to_string()));
    assert!(exts(MediaField::image("i")).contains(&"png".to_string()));
    assert_eq!(
        MediaField::audio("a").field_type(),
        "file",
        "cleaned up like any file field"
    );
}

// ── `.replace()` ─────────────────────────────────────────────────────────

/// `field` holding `old.mp3`, then a new upload saved up to its publication.
async fn replaced_by_new(media: &TestMedia, field: &mut MediaField) {
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    field.set_value("old.mp3");
    finalized(field, &media.staged("new.mp3", MP3_ID3)).await;
    field.publish_uploads().await.unwrap();
}

#[tokio::test]
async fn a_field_that_replaces_removes_the_old_file_once_the_write_is_committed() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast").replace();

    replaced_by_new(&media, &mut field).await;
    assert!(media.root.join("old.mp3").exists(), "kept until the commit");

    field.complete_uploads().await;
    assert!(media.root.join("new.mp3").exists());
    assert!(!media.root.join("old.mp3").exists());
    assert_eq!(field.value(), "new.mp3");
}

// ── `.replace()` in a request ────────────────────────────────────────────
// A request builds its form empty and fills it with the upload: the field
// never held the stored value. The update tells it (`replaced_file`).

#[tokio::test]
async fn an_update_tells_a_replacing_field_which_file_to_remove() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast").replace();
    assert!(!field.awaits_replaced_file(), "no upload yet");

    finalized(&mut field, &media.staged("new.mp3", MP3_ID3)).await;
    assert!(field.awaits_replaced_file());
    field.replaced_file("old.mp3");
    field.publish_uploads().await.unwrap();
    assert!(media.root.join("old.mp3").exists(), "kept until the commit");

    field.complete_uploads().await;
    assert!(media.root.join("new.mp3").exists());
    assert!(!media.root.join("old.mp3").exists());
}

#[tokio::test]
async fn an_update_removes_nothing_for_a_field_that_does_not_replace() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast");

    finalized(&mut field, &media.staged("new.mp3", MP3_ID3)).await;
    assert!(!field.awaits_replaced_file());
    field.replaced_file("old.mp3");
    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    assert!(media.root.join("new.mp3").exists());
    assert!(media.root.join("old.mp3").exists());
}

// Told what the row holds, but no new file was sent: nothing is replaced.
#[tokio::test]
async fn an_update_without_a_new_upload_removes_nothing() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast").replace();

    field.replaced_file("old.mp3");
    assert_eq!(field.upload.prev_value, None);
    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    assert!(media.root.join("old.mp3").exists());
}

#[tokio::test]
async fn a_field_that_does_not_replace_leaves_the_old_file() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast");

    replaced_by_new(&media, &mut field).await;
    field.complete_uploads().await;

    assert!(media.root.join("new.mp3").exists());
    assert!(media.root.join("old.mp3").exists());
}

#[tokio::test]
async fn a_field_that_replaces_keeps_the_old_file_when_the_write_is_rolled_back() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast").replace();

    replaced_by_new(&media, &mut field).await;
    field.rollback_uploads().await;

    assert!(!media.root.join("new.mp3").exists());
    assert!(media.root.join("old.mp3").exists());
    assert_eq!(field.value(), "old.mp3");
}

// Nothing stored before, or a stored file already gone from the disk: the
// new one is saved all the same.
#[tokio::test]
async fn replacing_with_nothing_to_remove_is_not_an_error() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();

    let mut first = MediaField::audio("podcast").replace();
    finalized(&mut first, &media.staged("first.mp3", MP3_ID3)).await;
    first.publish_uploads().await.unwrap();
    first.complete_uploads().await;
    assert!(media.root.join("first.mp3").exists());

    let mut gone = MediaField::audio("podcast").replace();
    gone.set_value("vanished.mp3");
    finalized(&mut gone, &media.staged("second.mp3", MP3_ID3)).await;
    gone.publish_uploads().await.unwrap();
    gone.complete_uploads().await;
    assert!(media.root.join("second.mp3").exists());
}

// The form is saved again without a new file: nothing was replaced.
#[tokio::test]
async fn a_field_saved_without_a_new_upload_keeps_its_file() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast").replace();
    field.set_value("old.mp3");

    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    assert!(media.root.join("old.mp3").exists());
}

#[tokio::test]
async fn a_field_taking_several_files_never_removes_one() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast").max_files(3).replace();

    replaced_by_new(&media, &mut field).await;
    field.complete_uploads().await;

    assert!(media.root.join("new.mp3").exists());
    assert!(media.root.join("old.mp3").exists());
}

// The value a column holds is not trusted: a path leaving MEDIA_ROOT, an
// absolute one, a staged one or several at once remove nothing.
#[tokio::test]
async fn a_previous_value_outside_the_media_root_removes_nothing() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let outside = media
        .root
        .parent()
        .unwrap()
        .join(format!("rq_victim_{}.mp3", uuid::Uuid::new_v4()));
    fs::write(&outside, MP3_ID3).unwrap();
    let name = outside.file_name().unwrap().to_str().unwrap().to_string();
    fs::create_dir(media.root.join(".staging-other")).unwrap();
    fs::write(media.root.join(".staging-other/theirs.mp3"), MP3_ID3).unwrap();
    fs::write(media.root.join("b.mp3"), MP3_ID3).unwrap();

    for (index, previous) in [
        format!("../{name}"),
        outside.to_string_lossy().into_owned(),
        ".staging-other/theirs.mp3".to_string(),
        "old.mp3,b.mp3".to_string(),
        "./old.mp3".to_string(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut field = MediaField::audio("podcast").replace();
        fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
        field.set_value("old.mp3");
        let staged = media.staged(&format!("new{index}.mp3"), MP3_ID3);
        finalized(&mut field, &staged).await;
        field.publish_uploads().await.unwrap();
        field.upload.prev_value = Some(previous.clone());

        field.complete_uploads().await;

        assert!(outside.exists(), "{previous}");
        assert!(
            media.root.join(".staging-other/theirs.mp3").exists(),
            "{previous}"
        );
        assert!(media.root.join("old.mp3").exists(), "{previous}");
        assert!(media.root.join("b.mp3").exists(), "{previous}");
    }
    let _ = fs::remove_file(&outside);
}

// A symlink stored as the previous file is left alone, and so is its target.
#[cfg(unix)]
#[tokio::test]
async fn a_previous_value_that_is_a_symlink_removes_nothing() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("target.mp3"), MP3_ID3).unwrap();
    std::os::unix::fs::symlink(media.root.join("target.mp3"), media.root.join("link.mp3")).unwrap();
    let mut field = MediaField::audio("podcast").replace();

    replaced_by_new(&media, &mut field).await;
    field.upload.prev_value = Some("link.mp3".into());
    field.complete_uploads().await;

    assert!(media.root.join("target.mp3").exists());
    assert!(media.root.join("link.mp3").exists());
}

// ── Publication through the batch ────────────────────────────────────────

#[tokio::test]
async fn publishing_leaves_none_of_the_batch_s_own_files_in_the_media_root() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let mut field = MediaField::audio("podcast");

    finalized(&mut field, &media.staged("ep.mp3", MP3_ID3)).await;
    field.publish_uploads().await.unwrap();

    let leftovers: Vec<_> = fs::read_dir(&media.root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".runique-"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

// The name of the second file is already taken: the first one is not
// published either, and both are still in staging for the request to remove.
#[tokio::test]
async fn the_files_of_one_field_are_published_all_or_none() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let first = media.staged("a.mp3", MP3_ID3);
    let second = media.staged("b.mp3", MP3_ID3);
    let mut field = MediaField::audio("podcast").max_files(2);
    finalized(&mut field, &format!("{first},{second}")).await;
    fs::write(media.root.join("b.mp3"), TEXT).unwrap();

    assert!(field.publish_uploads().await.is_err());

    assert!(!media.root.join("a.mp3").exists());
    assert_eq!(fs::read(media.root.join("b.mp3")).unwrap(), TEXT);
    assert!(Path::new(&first).exists());
    assert!(Path::new(&second).exists());
}

// The file is already published under that name: publishing again is
// refused, and the published file is the first one.
#[tokio::test]
async fn a_published_name_is_never_overwritten() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("ep.mp3"), TEXT).unwrap();
    let mut field = MediaField::audio("podcast");
    finalized(&mut field, &media.staged("ep.mp3", MP3_ID3)).await;

    assert!(field.publish_uploads().await.is_err());

    assert_eq!(fs::read(media.root.join("ep.mp3")).unwrap(), TEXT);
}

#[tokio::test]
async fn a_media_field_replaces_inside_its_upload_folder() {
    let _g = MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::create_dir(media.root.join("shows")).unwrap();
    fs::write(media.root.join("shows/old.mp3"), MP3_ID3).unwrap();
    fs::write(media.root.join("old.mp3"), MP3_ID3).unwrap();
    let mut field = MediaField::audio("podcast").upload_to("shows").replace();
    field.set_value("shows/old.mp3");

    finalized(&mut field, &media.staged("new.mp3", MP3_ID3)).await;
    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    assert_eq!(field.value(), "shows/new.mp3");
    assert!(media.root.join("shows/new.mp3").exists());
    assert!(!media.root.join("shows/old.mp3").exists());
    assert!(
        media.root.join("old.mp3").exists(),
        "same name, other folder"
    );
}
