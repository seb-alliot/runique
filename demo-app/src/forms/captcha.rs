use runique::prelude::*;
use serde::Serialize;

/// The email and the message of a contact form, common to the three below.
fn contact_fields(form: &mut Forms) {
    form.field(&TextField::email("email").label("Votre email").required());
    form.field(
        &TextField::textarea("message")
            .label("Votre message")
            .required(),
    );
}

// --- CONTACT, CAPTCHA À GLISSER ---
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct SlideContactForm {
    pub form: Forms,
}

impl FormAccess for SlideContactForm {
    fn register_fields(form: &mut Forms) {
        contact_fields(form);
        form.field(&CaptchaField::slide("captcha").label("Vérification"));
    }
    impl_form_access!();
}

impl RuniqueForm for SlideContactForm {}

// --- CONTACT, CAPTCHA À DÉPOSER ---
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct PlaceContactForm {
    pub form: Forms,
}

impl FormAccess for PlaceContactForm {
    fn register_fields(form: &mut Forms) {
        contact_fields(form);
        form.field(&CaptchaField::place("captcha").label("Vérification"));
    }
    impl_form_access!();
}

impl RuniqueForm for PlaceContactForm {}

// --- CONTACT, CAPTCHA À TOURNER ---
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct RotateContactForm {
    pub form: Forms,
}

impl FormAccess for RotateContactForm {
    fn register_fields(form: &mut Forms) {
        contact_fields(form);
        form.field(&CaptchaField::rotate("captcha").label("Vérification"));
    }
    impl_form_access!();
}

impl RuniqueForm for RotateContactForm {}
