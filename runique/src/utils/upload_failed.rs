use crate::translation::t;

/// What the visitor reads when an upload can't be written: the detail (a
/// server path, an OS error) goes to the log only.
pub(crate) fn upload_failed(detail: String) -> String {
    tracing::warn!(error = %detail, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::UPLOAD_NOT_WRITTEN));
    t(runique_i18n::keys::framework::forms::error::UPLOAD_FAILED).into_owned()
}
