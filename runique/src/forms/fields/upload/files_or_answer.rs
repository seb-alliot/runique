use crate::forms::{fields::upload::UploadCheck, traits::form_field::FormField};

/// The files `check` passed, or, when there are none to look at, the
/// answer of the validation of `field`, with its error set.
pub(crate) fn files_or_answer(
    field: &mut impl FormField,
    check: UploadCheck,
) -> Result<Vec<String>, bool> {
    match check {
        UploadCheck::Required(msg) => {
            field.set_error(msg);
            Err(false)
        }
        UploadCheck::Empty => {
            field.clear_error();
            Err(true)
        }
        UploadCheck::Refused(msg) => {
            field.get_field_config_mut().value.clear();
            field.set_error(msg);
            Err(false)
        }
        UploadCheck::Files(files) => Ok(files),
    }
}
