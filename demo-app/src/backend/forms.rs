use runique::prelude::*;

use crate::{
    backend::{FieldGroup, lang::msg},
    entities::{code_example, demo_page, form_field, page_doc_link},
    forms::{ComponentsForm, ImageForm},
};

pub async fn fetch_upload_data(db: &ADb) -> (Vec<code_example::Model>, Vec<page_doc_link::Model>) {
    crate::backend::fetch_page_examples("upload_image", db).await
}

pub struct HelpersData {
    pub path_id: Option<String>,
    pub search_value: Option<String>,
    pub cleaned_search: Option<String>,
}

pub fn extract_helpers_data(request: &Request, cleaned_search: Option<String>) -> HelpersData {
    HelpersData {
        path_id: request.get_path("id").map(|s| s.to_string()),
        search_value: request.get_query("search").map(|s| s.to_string()),
        cleaned_search,
    }
}

pub async fn handle_upload_image(request: &mut Request, form: ImageForm) -> AppResult<Response> {
    crate::backend::inject_globals(request).await;
    let template = "forms/upload_image.html";
    let db = request.engine.db.clone();
    let (code_examples, doc_links) = fetch_upload_data(&db).await;

    match ValidationForm::try_form(form, request).await {
        Ok(validated) => {
            let mut form = validated.into_form();
            if let Err(error) = form.forms_mut().publish_uploads().await {
                error!(request.notices => &error);
                return Ok(Redirect::to("/upload-image").into_response());
            }
            form.forms_mut().complete_uploads().await;
            success!(request.notices => msg("File uploaded successfully!", "Fichier envoyé !"));
            Ok(Redirect::to("/upload-image").into_response())
        }
        Err(mut form) => {
            crate::backend::lang::localize_errors(form.forms_mut());
            // Not sent (first display): show the blank form. Sent but
            // invalid: this route redirects with a flash instead of
            // re-rendering inline (unlike the other form handlers).
            if !form.is_submitted() {
                context_update!(request => {
                    "title"         => "Upload a file",
                    "image_form"    => &form,
                    "code_examples" => &code_examples,
                    "doc_links"     => &doc_links,
                });
                request.render(template)
            } else {
                let errors = form.forms().errors();
                let msg = if errors.is_empty() {
                    msg("Validation error", "Erreur de validation").to_string()
                } else {
                    errors.values().cloned().collect::<Vec<_>>().join(" | ")
                };
                error!(request.notices => &msg);
                Ok(Redirect::to("/upload-image").into_response())
            }
        }
    }
}

/// Shows the form again with what was sent, refused or not. Nothing is saved:
/// without `publish_uploads`, the files sent go away with the request.
pub async fn handle_components_form(
    request: &mut Request,
    form: ComponentsForm,
) -> AppResult<Response> {
    crate::backend::inject_globals(request).await;
    let form = match ValidationForm::try_form(form, request).await {
        Ok(validated) => {
            context_update!(request => {
                "messages" => flash_now!(success => msg("The form is valid. Nothing was saved.", "Le formulaire est valide. Rien n'a été enregistré.")),
            });
            validated.into_form()
        }
        Err(form) => {
            if form.is_submitted() {
                context_update!(request => {
                    "messages" => flash_now!(error => msg("Please correct the errors below", "Veuillez corriger les erreurs ci-dessous")),
                });
            }
            form
        }
    };
    context_update!(request => {
        "title"           => msg("Form components", "Composants de formulaire"),
        "description"     => msg("Every field component of Runique in one form, with its states and its errors.", "Tous les composants de champ de Runique dans un seul formulaire, avec leurs états et leurs erreurs."),
        "components_form" => &form,
    });
    request.render("formulaires/composants.html")
}

pub async fn get_field_groups(db: &ADb) -> Vec<FieldGroup> {
    let page = search!(demo_page::Entity => Slug eq "formulaires_champs")
        .first(db)
        .await
        .unwrap_or(None);

    let form_fields = if let Some(ref p) = page {
        form_field::Entity::find()
            .filter(form_field::Column::PageId.eq(p.id))
            .order_by_asc(form_field::Column::SortOrder)
            .all(db)
            .await
            .unwrap_or_default()
    } else {
        vec![]
    };

    let mut groups: Vec<FieldGroup> = vec![];
    for field in form_fields {
        if groups.last().map(|g: &FieldGroup| g.type_name.as_str()) != Some(&field.field_type) {
            groups.push(FieldGroup {
                type_name: field.field_type.clone(),
                fields: vec![],
            });
        }
        groups.last_mut().unwrap().fields.push(field);
    }
    groups
}
