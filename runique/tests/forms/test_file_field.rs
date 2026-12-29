//! Tests : forms/fields/file.rs
//! Couvre : AllowedExtensions, FileUploadConfig, IntoUploadPath, FileField builders, FileField::validate()

use runique::{
    config::StaticConfig,
    forms::{
        fields::{
            MediaField,
            file::FileField,
            upload::{AllowedExtensions, FileSize, FileUploadConfig},
        },
        traits::form_field::FormField,
    },
};

use crate::helpers::temp::TempDir;

// ═══════════════════════════════════════════════════════════════
// AllowedExtensions
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_allowed_extensions_images() {
    let ext = AllowedExtensions::images();
    assert!(ext.extensions.contains(&"jpg".to_string()));
    assert!(ext.extensions.contains(&"png".to_string()));
    assert!(ext.extensions.contains(&"webp".to_string()));
}

#[test]
fn test_allowed_extensions_documents() {
    let ext = AllowedExtensions::documents();
    assert!(ext.extensions.contains(&"pdf".to_string()));
    assert!(ext.extensions.contains(&"docx".to_string()));
}

#[test]
fn test_allowed_extensions_any_empty_list() {
    let ext = AllowedExtensions::any();
    assert!(ext.extensions.is_empty());
}

#[test]
fn test_allowed_extensions_new_custom() {
    let ext = AllowedExtensions::new(vec!["rs", "toml"]);
    assert!(ext.extensions.contains(&"rs".to_string()));
    assert!(ext.extensions.contains(&"toml".to_string()));
}

#[test]
fn test_is_allowed_svg_always_blocked() {
    let ext = AllowedExtensions::any();
    assert!(!ext.is_allowed("photo.svg"));
    assert!(!ext.is_allowed("icon.SVG"));
}

#[test]
fn what_a_browser_runs_as_a_page_is_refused_whatever_the_list() {
    let any = AllowedExtensions::any();
    for name in [
        "x.html", "x.HTM", "x.xhtml", "x.js", "x.mjs", "x.xml", "x.svgz", "x.shtml",
    ] {
        assert!(!any.is_allowed(name), "{name}");
    }
    // Even a list that names one keeps it out.
    let listed = AllowedExtensions::new(vec!["html", "pdf"]);
    assert!(!listed.is_allowed("page.html"));
    assert!(listed.is_allowed("doc.pdf"));
    // A name that only contains the word is not the extension.
    assert!(any.is_allowed("html-notes.txt"));
}

#[test]
fn test_is_allowed_empty_list_allows_all() {
    let ext = AllowedExtensions::any();
    assert!(ext.is_allowed("file.jpg"));
    assert!(ext.is_allowed("file.pdf"));
    assert!(ext.is_allowed("file.rs"));
}

#[test]
fn test_is_allowed_matched_extension() {
    let ext = AllowedExtensions::images();
    assert!(ext.is_allowed("photo.jpg"));
    assert!(ext.is_allowed("photo.PNG"));
}

#[test]
fn test_is_allowed_unmatched_extension() {
    let ext = AllowedExtensions::images();
    assert!(!ext.is_allowed("document.pdf"));
}

#[test]
fn test_is_allowed_no_extension() {
    let ext = AllowedExtensions::images();
    assert!(!ext.is_allowed("Makefile"));
}

// ═══════════════════════════════════════════════════════════════
// FileUploadConfig
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_file_upload_config_default() {
    let cfg = FileUploadConfig::default();
    assert!(cfg.upload_to.is_none());
    assert!(cfg.max_size.is_some());
}

#[test]
fn test_file_upload_config_new() {
    let cfg = FileUploadConfig::new();
    assert!(cfg.upload_to.is_none());
}

#[test]
fn test_file_upload_config_max_size() {
    let cfg = FileUploadConfig::new().max_size(FileSize::mb(5));
    assert_eq!(cfg.max_size, Some(5 * 1024 * 1024));
}

#[test]
fn test_file_upload_config_upload_to() {
    let cfg = FileUploadConfig::new().upload_to("media/avatars".to_string());
    let f = cfg.upload_to.unwrap();
    assert_eq!(f("avatar"), "media/avatars");
}

// ═══════════════════════════════════════════════════════════════
// IntoUploadPath
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_into_upload_path_str() {
    let field = MediaField::image("avatar").upload_to("media/photos");
    let f = field.upload.upload_config.upload_to.unwrap();
    assert_eq!(f("avatar"), "media/photos");
}

#[test]
fn test_into_upload_path_string() {
    let path = "media/docs".to_string();
    let field = FileField::document("doc").upload_to(path);
    let f = field.upload.upload_config.upload_to.unwrap();
    assert_eq!(f("doc"), "media/docs");
}

// The root of MEDIA_ROOT: `finalize` prefixes every upload path with it, so
// returning it here would nest it into itself.
#[test]
fn test_into_upload_path_static_config() {
    let config = StaticConfig::from_env();
    let field = MediaField::image("pic").upload_to(&config);
    let f = field.upload.upload_config.upload_to.unwrap();
    assert_eq!(f("pic"), "");
}

// ═══════════════════════════════════════════════════════════════
// FileField builders
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_file_field_image() {
    let f = MediaField::image("photo");
    assert_eq!(f.base.name, "photo");
    assert!(
        f.upload
            .allowed_extensions
            .extensions
            .contains(&"jpg".to_string())
    );
}

#[test]
fn test_file_field_document() {
    let f = FileField::document("cv");
    assert_eq!(f.base.name, "cv");
    assert!(
        f.upload
            .allowed_extensions
            .extensions
            .contains(&"pdf".to_string())
    );
}

#[test]
fn test_file_field_any() {
    let f = FileField::any("attachment");
    assert_eq!(f.base.name, "attachment");
    assert!(f.upload.allowed_extensions.extensions.is_empty());
}

#[test]
fn test_file_field_label() {
    let f = MediaField::image("pic").label("Profile photo");
    assert_eq!(f.base.label, "Profile photo");
}

#[test]
fn test_file_field_max_size() {
    let f = MediaField::image("pic").max_size(FileSize::mb(2));
    assert_eq!(f.upload.upload_config.max_size, Some(2 * 1024 * 1024));
}

// Every field of a form goes through `GenericField`: the size override has
// to reach the file field behind it, within the model's ceiling.
#[test]
fn a_form_lowers_the_size_of_a_file_field_within_its_ceiling() {
    let mut form = runique::forms::Forms::new("csrf");
    form.field(&MediaField::image("pic").max_size(FileSize::mb(2)));
    assert_eq!(form.fields()["pic"].model_max_size(), Some(2 * 1024 * 1024));

    assert!(form.field_max_size("pic", FileSize::mb(1)).is_ok());
    assert!(
        form.field_max_size("pic", FileSize::mb(2)).is_ok(),
        "the ceiling itself"
    );
    assert!(
        form.field_max_size("pic", FileSize::mb(3)).is_err(),
        "above the ceiling"
    );
}

#[test]
fn test_file_field_max_files() {
    let f = FileField::any("gallery").max_files(5);
    assert_eq!(f.upload.max_files, Some(5));
    assert!(f.base.html_attributes.contains_key("multiple"));
}

#[test]
fn test_file_field_max_files_single_no_multiple_attr() {
    let f = FileField::any("file").max_files(1);
    assert_eq!(f.upload.max_files, Some(1));
    assert!(!f.base.html_attributes.contains_key("multiple"));
}

#[test]
fn test_file_field_required() {
    let f = MediaField::image("photo").required();
    assert!(f.base.is_required.choice);
}

#[test]
fn test_file_field_max_dimensions() {
    let f = MediaField::image("thumb").max_dimensions(800, 600);
    assert_eq!(f.max_width, Some(800));
    assert_eq!(f.max_height, Some(600));
}

#[test]
fn test_file_field_allowed_extensions_override() {
    let f = FileField::any("file").allowed_extensions(vec!["zip", "tar"]);
    assert!(
        f.upload
            .allowed_extensions
            .extensions
            .contains(&"zip".to_string())
    );
    assert!(
        f.upload
            .allowed_extensions
            .extensions
            .contains(&"tar".to_string())
    );
}

#[test]
fn test_file_field_upload_to_env() {
    let f = MediaField::image("avatar").upload_to_env();
    let upload_to = f.upload.upload_config.upload_to.unwrap();
    assert_eq!(upload_to("avatar"), "avatar", "relative to MEDIA_ROOT");
}

// ═══════════════════════════════════════════════════════════════
// FileField::validate()
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_file_field_validate_required_empty_fails() {
    let mut f = MediaField::image("photo").required();
    f.set_value("");
    assert!(!f.validate().await);
    assert!(f.error().is_some());
}

#[tokio::test]
async fn test_file_field_validate_not_required_empty_passes() {
    let mut f = MediaField::image("photo");
    f.set_value("");
    assert!(f.validate().await);
    assert!(f.error().is_none());
}

#[tokio::test]
async fn test_file_field_validate_extension_blocked() {
    let mut f = MediaField::image("photo");
    // .svg is always blocked
    f.set_value("photo.svg");
    assert!(!f.validate().await);
    assert!(f.error().is_some());
}

#[tokio::test]
async fn test_file_field_validate_custom_extension_blocked() {
    let mut f = FileField::any("file").allowed_extensions(vec!["pdf"]);
    f.set_value("script.exe");
    assert!(!f.validate().await);
    assert!(f.error().is_some());
}

#[tokio::test]
async fn test_file_field_validate_max_files_exceeded() {
    let mut f = FileField::any("gallery").max_files(2);
    // 3 files, max is 2 → fail
    f.set_value("a.jpg,b.jpg,c.jpg");
    assert!(!f.validate().await);
    assert!(f.error().is_some());
}

#[tokio::test]
async fn test_file_field_validate_max_files_exact() {
    let mut f = FileField::document("docs").max_files(2);
    // Extension "pdf" is allowed, 2 files exactly at limit
    // Files don't exist → image validation (FileType::Document) skips is_valid_path
    // Size check uses metadata → Err (file not found) → skipped
    f.set_value("a.pdf,b.pdf");
    // Should pass extension + count, and no image check for Document type
    assert!(f.validate().await);
}

#[tokio::test]
async fn test_file_field_validate_image_not_found_fails() {
    let mut f = MediaField::image("photo");
    // jpg extension passes, but file doesn't exist → is_valid_path returns false
    f.set_value("nonexistent_file_abc.jpg");
    assert!(!f.validate().await);
    assert!(f.error().is_some());
}

// ═══════════════════════════════════════════════════════════════
// model_max_size — plafond immuable + apply_max_size_bounded
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_max_size_sets_model_ceiling() {
    let f = MediaField::image("avatar").max_size(FileSize::mb(5));
    assert_eq!(f.upload.model_max_size, Some(5 * 1024 * 1024));
    assert_eq!(f.upload.upload_config.max_size, Some(5 * 1024 * 1024));
}

#[test]
fn test_override_within_limit_ok() {
    let mut f = MediaField::image("avatar").max_size(FileSize::mb(5));
    assert!(f.set_max_size_bounded(FileSize::mb(3)).is_ok());
    assert_eq!(f.upload.upload_config.max_size, Some(3 * 1024 * 1024));
}

#[test]
fn test_override_equal_limit_ok() {
    let mut f = MediaField::image("avatar").max_size(FileSize::mb(5));
    assert!(f.set_max_size_bounded(FileSize::mb(5)).is_ok());
    assert_eq!(f.upload.upload_config.max_size, Some(5 * 1024 * 1024));
}

#[test]
fn test_override_exceeds_limit_err() {
    let mut f = MediaField::image("avatar").max_size(FileSize::mb(5));
    let result = f.set_max_size_bounded(FileSize::mb(6));
    assert!(result.is_err());
    let msg = result.unwrap_err();
    // Le message entier : `contains("6.0")` accepte aussi une taille mal
    // calculée qui finit par le même chiffre (6597069766656.0).
    assert_eq!(
        msg,
        runique::translation::tf(
            runique_i18n::keys::framework::forms::error::MAX_SIZE_ABOVE_MODEL,
            &["6.0", "5.0"]
        )
    );
    // plafond modèle inchangé
    assert_eq!(f.upload.model_max_size, Some(5 * 1024 * 1024));
    // valeur effective inchangée (rollback implicite)
    assert_eq!(f.upload.upload_config.max_size, Some(5 * 1024 * 1024));
}

#[test]
fn test_override_no_model_limit_always_ok() {
    let mut f = MediaField::image("avatar");
    assert!(f.upload.model_max_size.is_none());
    assert!(f.set_max_size_bounded(FileSize::mb(100)).is_ok());
    assert_eq!(f.upload.upload_config.max_size, Some(100 * 1024 * 1024));
}

#[test]
fn test_model_ceiling_preserved_after_override() {
    let mut f = MediaField::image("avatar").max_size(FileSize::mb(5));
    f.set_max_size_bounded(FileSize::mb(2)).unwrap();
    assert_eq!(f.upload.model_max_size, Some(5 * 1024 * 1024));
    assert_eq!(f.upload.upload_config.max_size, Some(2 * 1024 * 1024));
}

// ═══════════════════════════════════════════════════════════════
// FileField::finalize()
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_file_field_finalize_no_upload_to_ok() {
    let mut f = FileField::any("file");
    f.set_value("some.pdf");
    assert!(f.finalize().await.is_ok());
}

#[tokio::test]
async fn test_file_field_finalize_empty_value_ok() {
    let mut f = FileField::any("file").upload_to("media/files");
    f.set_value("");
    assert!(f.finalize().await.is_ok());
}

#[tokio::test]
async fn test_file_field_finalize_nonexistent_file_keeps_path() {
    let mut f = FileField::any("file").upload_to("media/files");
    f.set_value("nonexistent_xyz.pdf");
    // File doesn't exist → path kept as-is, no error
    assert!(f.finalize().await.is_ok());
    assert!(f.value().contains("nonexistent_xyz.pdf"));
}

// ═══════════════════════════════════════════════════════════════
// validate() sur de vrais fichiers — écrits depuis les survivants
// cargo-mutants (2026-10-07) : dimensions et taille jamais vérifiées
// ═══════════════════════════════════════════════════════════════

/// `name` in a fresh folder, removed with the returned guard.
fn temp_path(name: &str) -> (TempDir, String) {
    let dir = TempDir::new("rq_file");
    let path = dir.join(name).to_string_lossy().into_owned();
    (dir, path)
}

fn png(width: u32, height: u32) -> (TempDir, String) {
    let (dir, path) = temp_path("img.png");
    image::RgbImage::new(width, height).save(&path).unwrap();
    (dir, path)
}

async fn image_accepted(path: &str) -> bool {
    let mut f = MediaField::image("photo").max_dimensions(100, 100);
    f.set_value(path);
    f.validate().await
}

#[tokio::test]
async fn test_image_at_the_maximum_dimensions_is_accepted() {
    assert!(image_accepted(&png(100, 100).1).await);
}

#[tokio::test]
async fn test_image_one_pixel_too_wide_or_too_tall_is_refused() {
    assert!(!image_accepted(&png(101, 100).1).await, "too wide");
    assert!(!image_accepted(&png(100, 101).1).await, "too tall");
}

#[tokio::test]
async fn test_file_too_large_reports_the_maximum_size() {
    let (_big, path) = temp_path("big.pdf");
    std::fs::write(&path, vec![0u8; 5 * 512 * 1024]).unwrap(); // 2.5 MB
    let mut f = FileField::document("doc").max_size(FileSize::mb(1));
    f.set_value(&path);
    assert!(!f.validate().await);
    let err = f.error().cloned().unwrap_or_default();
    // A generic message with the limit: the stored name is a random UUID,
    // which tells the visitor nothing.
    assert!(err.contains("1.0"), "the maximum size: {err}");
    assert!(!err.contains("big"), "no file name: {err}");

    // The other side: a file under the limit passes.
    let (_small, small) = temp_path("small.pdf");
    std::fs::write(&small, vec![0u8; 512 * 1024]).unwrap(); // 0.5 MB
    let mut f = FileField::document("doc").max_size(FileSize::mb(1));
    f.set_value(&small);
    assert!(f.validate().await, "{:?}", f.error());
}
