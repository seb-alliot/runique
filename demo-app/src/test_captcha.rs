use runique::prelude::*;

use crate::{
    forms::{PlaceContactForm, RotateContactForm, SlideContactForm},
    test_deux_formulaires::constat,
};

/// Trois formulaires de contact indépendants, un par captcha. Chacun a son nom
/// et sa validation : seul celui qui est envoyé est validé.
pub async fn captcha(mut request: Request) -> AppResult<Response> {
    let slide: SlideContactForm = request.form("captcha_slide");
    let place: PlaceContactForm = request.form("captcha_place");
    let rotate: RotateContactForm = request.form("captcha_rotate");
    let methode = request.method.to_string();
    let methode_sure = request.method.is_safe();

    let (slide, constat_slide) = constat(
        ValidationForm::try_form(slide, &request).await,
        "captcha_slide",
        methode_sure,
    );
    let (place, constat_place) = constat(
        ValidationForm::try_form(place, &request).await,
        "captcha_place",
        methode_sure,
    );
    let (rotate, constat_rotate) = constat(
        ValidationForm::try_form(rotate, &request).await,
        "captcha_rotate",
        methode_sure,
    );

    context_update!(request => {
        "methode"     => &methode,
        "constats"    => &[constat_slide, constat_place, constat_rotate],
        "slide_form"  => &slide,
        "place_form"  => &place,
        "rotate_form" => &rotate,
    });
    request.render("test_captcha.html")
}
