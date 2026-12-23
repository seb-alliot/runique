use chrono::NaiveTime;
use runique::{forms::fields::BinaryField, prelude::*};

use crate::backend::lang::{msg, visitor_lang};

const FORM_ERROR: &str = "form_error";
const ERROR_ON_EVERY_FIELD: &str = "error_on_every_field";

/// Every field Runique offers, rendered by its default components, to check
/// their HTML by eye. Nothing is stored.
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct ComponentsForm {
    pub form: Forms,
}

impl FormAccess for ComponentsForm {
    impl_form_access!();
    // The page shows the fields in this order: the CSRF token and the form's
    // name come with the first one, the honeypot with the last.
    fn register_fields(form: &mut Forms) {
        errors_fields(form);
        text_fields(form);
        number_fields(form);
        boolean_fields(form);
        checkbox_fields(form);
        radio_fields(form);
        select_fields(form);
        datetime_fields(form);
        file_fields(form);
        color_fields(form);
        special_fields(form);
        form.field(&HiddenField::new("hidden"));
        form.add_value("hidden", "runique");
    }
}

#[async_trait]
impl RuniqueForm for ComponentsForm {
    // Not in `clean()`, which only runs once every field is valid: the errors
    // asked for show along with the fields' own.
    async fn clean_field(&mut self, name: &str) -> bool {
        if name == FORM_ERROR && self.cleaned::<bool>(FORM_ERROR) == Some(true) {
            self.forms_mut().errors.push(
                msg(
                    "Error of the form itself, requested below.",
                    "Erreur du formulaire lui-même, demandée ci-dessous.",
                )
                .to_string(),
            );
            return false;
        }
        if self.cleaned::<bool>(ERROR_ON_EVERY_FIELD) == Some(true)
            && let Some(field) = self.forms_mut().field_mut(name)
            && field.field_type() != "hidden"
        {
            if field.error().is_none() {
                field.set_error(msg("Requested error.", "Erreur demandée.").to_string());
            }
            return false;
        }
        true
    }
}

impl ComponentsForm {
    pub fn in_language(mut self) -> Self {
        if visitor_lang() == "fr" {
            let form = self.forms_mut();
            for (name, label) in FRENCH_LABELS {
                form.field_label(name, label);
            }
            form.field_placeholder("text", "De 3 à 40 caractères")
                .field_placeholder("textarea", "Plusieurs lignes")
                .field_placeholder("select", "Choisissez un langage")
                .field_placeholder("select_replaced", "Choisissez un framework");
            if let Some(field) = form.field_mut("text_readonly") {
                field.set_readonly(true, Some("Cette valeur ne peut pas être modifiée."));
            }
            if let Some(field) = form.field_mut("text_disabled") {
                field.set_disabled(true, Some("Ce champ est fermé."));
            }
        }
        self
    }
}

fn languages() -> Vec<ChoiceOption> {
    vec![
        ChoiceOption::new("rust", "Rust"),
        ChoiceOption::new("python", "Python"),
        ChoiceOption::new("go", "Go"),
    ]
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a date of the calendar")
}

fn time(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).expect("a time of the day")
}

fn errors_fields(form: &mut Forms) {
    form.field(&BooleanField::new(FORM_ERROR).label("Add an error to the form itself"));
    form.field(&BooleanField::new(ERROR_ON_EVERY_FIELD).label("Put every field in error"));
}

fn text_fields(form: &mut Forms) {
    form.field(
        &TextField::text("text")
            .label("Text, required, 3 to 40 characters")
            .placeholder("3 to 40 characters")
            .min_length(3, "")
            .max_length(40, "")
            .required(),
    );
    form.field(&TextField::text("text_initial").label("Text, initial value"));
    form.field(
        &TextField::text("text_readonly")
            .label("Text, readonly, with its message")
            .readonly("This value cannot be changed."),
    );
    form.field(
        &TextField::text("text_disabled")
            .label("Text, disabled, with its message")
            .disabled("This field is closed."),
    );
    form.field(
        &TextField::email("email")
            .label("Email")
            .placeholder("name@example.com"),
    );
    form.field(
        &TextField::password("password")
            .label("Password, never shown again")
            .placeholder("••••••••"),
    );
    form.field(
        &TextField::url("url")
            .label("URL")
            .placeholder("https://example.com"),
    );
    form.field(
        &TextField::phone("phone")
            .label("Phone")
            .placeholder("+33 6 12 34 56 78"),
    );
    form.field(
        &TextField::textarea("textarea")
            .label("Textarea, required, 4 rows")
            .placeholder("Several lines")
            .rows(4)
            .required(),
    );
    form.field(
        &TextField::textarea("textarea_readonly")
            .label("Textarea, readonly")
            .rows(4),
    );
    form.field(
        &TextField::textarea("textarea_disabled")
            .label("Textarea, disabled")
            .rows(4),
    );
    form.field(
        &TextField::richtext("richtext")
            .label("Rich text, default number of rows")
            .placeholder("<p>…</p>"),
    );

    form.add_value("text_initial", "Runique");
    form.add_value("text_readonly", "Runique");
    form.add_value("text_disabled", "Runique");
    form.add_value("textarea_readonly", "Axum\nSeaORM\nTera");
    form.add_value("textarea_disabled", "Axum\nSeaORM\nTera");
    form.add_value(
        "richtext",
        "<p><strong>Axum</strong>, <em>SeaORM</em>, Tera</p>",
    );
    form.field_readonly("textarea_readonly", true)
        .field_disabled("textarea_disabled", true);
}

fn number_fields(form: &mut Forms) {
    form.field(
        &NumericField::integer("integer")
            .label("Integer, required, 1 to 10")
            .placeholder("5")
            .min_i64(1, "")
            .max_i64(10, "")
            .required(),
    );
    form.field(&NumericField::integer("integer_readonly").label("Integer, readonly"));
    form.field(&NumericField::integer("integer_disabled").label("Integer, disabled"));
    form.field(
        &NumericField::float("float")
            .label("Float, 0 or more")
            .placeholder("3.14")
            .min(0.0, ""),
    );
    form.field(
        &NumericField::decimal("decimal")
            .label("Decimal, 0.5 to 999.99, 2 digits after the point")
            .placeholder("12.50")
            .digits(0, 2)
            .min(0.5, "")
            .max(999.99, ""),
    );
    form.field(&NumericField::percent("percent").label("Percentage, initial value"));
    form.field(
        &NumericField::percent("percent_bounds")
            .label("Percentage, 5 to 50")
            .min(5.0, "")
            .max(50.0, ""),
    );
    form.field(
        &NumericField::range("range", 10.0, 100.0, 50.0)
            .label("Range, 10 to 100, step 5")
            .step(5.0),
    );

    form.add_value("integer_readonly", "42");
    form.add_value("integer_disabled", "42");
    form.add_value("percent", "20");
    form.field_readonly("integer_readonly", true)
        .field_disabled("integer_disabled", true);
}

fn boolean_fields(form: &mut Forms) {
    form.field(&BooleanField::new("boolean").label("Unchecked box"));
    form.field(
        &BooleanField::new("boolean_required")
            .label("Required box")
            .required(),
    );
    form.field(
        &BooleanField::new("boolean_checked")
            .label("Box checked at first")
            .checked(),
    );
    form.field(
        &BooleanField::new("boolean_readonly")
            .label("Box, readonly")
            .checked(),
    );
    form.field(
        &BooleanField::new("boolean_disabled")
            .label("Box, disabled")
            .checked(),
    );
    form.field(&BooleanField::radio("boolean_radio").label("Single radio button"));

    form.field_readonly("boolean_readonly", true)
        .field_disabled("boolean_disabled", true);
}

fn checkbox_fields(form: &mut Forms) {
    form.field(
        &CheckboxField::new("checkbox")
            .label("Several choices, required")
            .choices(languages())
            .required(),
    );
    form.field(
        &CheckboxField::new("checkbox_initial")
            .label("Several choices, two checked at first")
            .choices(languages()),
    );
    form.field(
        &CheckboxField::new("checkbox_readonly")
            .label("Several choices, readonly")
            .choices(languages()),
    );
    form.field(
        &CheckboxField::new("checkbox_disabled")
            .label("Several choices, disabled")
            .choices(languages()),
    );

    form.add_value("checkbox_initial", "rust,go");
    form.add_value("checkbox_readonly", "rust");
    form.add_value("checkbox_disabled", "rust");
    form.field_readonly("checkbox_readonly", true)
        .field_disabled("checkbox_disabled", true);
}

fn radio_fields(form: &mut Forms) {
    form.field(
        &RadioField::new("radio")
            .label("One choice, required")
            .choices(languages())
            .required(),
    );
    form.field(
        &RadioField::new("radio_initial")
            .label("One choice, initial value")
            .choices(languages()),
    );
    form.field(
        &RadioField::new("radio_readonly")
            .label("One choice, readonly")
            .choices(languages()),
    );
    form.field(
        &RadioField::new("radio_disabled")
            .label("One choice, disabled")
            .choices(languages()),
    );

    form.add_value("radio_initial", "python");
    form.add_value("radio_readonly", "python");
    form.add_value("radio_disabled", "python");
    form.field_readonly("radio_readonly", true)
        .field_disabled("radio_disabled", true);
}

fn select_fields(form: &mut Forms) {
    form.field(
        &ChoiceField::new("select")
            .label("List, required, with a placeholder")
            .choices(languages())
            .required(),
    );
    form.field(
        &ChoiceField::new("select_initial")
            .label("List, initial value")
            .choices(languages()),
    );
    form.field(
        &ChoiceField::new("select_multiple")
            .label("Multiple list, two selected at first")
            .choices(languages())
            .multiple(),
    );
    // The view replaces it with a list (`field_choices`), which keeps the
    // placeholder and the required mark given here.
    form.field(
        &TextField::text("select_replaced")
            .placeholder("Choose a framework")
            .required(),
    );
    form.field(
        &ChoiceField::new("select_readonly")
            .label("List, readonly")
            .choices(languages()),
    );
    form.field(
        &ChoiceField::new("select_disabled")
            .label("List, disabled")
            .choices(languages()),
    );

    form.add_value("select_initial", "python");
    form.add_value("select_multiple", "rust,go");
    form.add_value("select_readonly", "python");
    form.add_value("select_disabled", "python");
    form.field_placeholder("select", "Choose a language")
        .field_readonly("select_readonly", true)
        .field_disabled("select_disabled", true);
}

fn datetime_fields(form: &mut Forms) {
    form.field(
        &DateField::new("date")
            .label("Date, required, 2020 to 2030")
            .min(date(2020, 1, 1), "")
            .max(date(2030, 12, 31), "")
            .required(),
    );
    form.field(&DateField::new("date_readonly").label("Date, readonly"));
    form.field(&DateField::new("date_disabled").label("Date, disabled"));
    form.field(
        &TimeField::new("time")
            .label("Time, 08:00 to 18:00")
            .min(time(8, 0), "")
            .max(time(18, 0), ""),
    );
    form.field(
        &DateTimeField::new("datetime")
            .label("Date and time, initial value, 2020 to 2030")
            .min(date(2020, 1, 1).and_time(time(0, 0)), "")
            .max(date(2030, 12, 31).and_time(time(23, 59)), ""),
    );
    form.field(
        &DurationField::new("duration")
            .label("Duration, 60 to 3600 seconds")
            .min_seconds(60, "")
            .max_seconds(3600, ""),
    );
    form.field(&DurationField::new("duration_free").label("Duration, no bounds"));

    form.add_value("date_readonly", "2026-01-15");
    form.add_value("date_disabled", "2026-01-15");
    form.add_value("datetime", "2026-01-15T14:30");
    form.add_value("duration", "90");
    form.field_readonly("date_readonly", true)
        .field_disabled("date_disabled", true);
}

fn file_fields(form: &mut Forms) {
    form.field(
        &FileField::document("document")
            .label("Document, required, 2 MB")
            .max_size(FileSize::mb(2))
            .required(),
    );
    form.field(&FileField::any("any_file").label("Any file, default size"));
    form.field(
        &FileField::any("any_file_kb")
            .label("Any file, 300 KB")
            .max_size(FileSize::kb(300)),
    );
    form.field(
        &FileField::any("any_file_bytes")
            .label("Any file, 512 bytes")
            .max_size(FileSize::bytes(512)),
    );
    form.field(
        &FileField::document("documents")
            .label("Several documents, 3 at most")
            .max_files(3),
    );
    form.field(
        &MediaField::image("image")
            .label("Image, 1920 × 1080 at most")
            .max_size(FileSize::mb(5))
            .max_dimensions(1920, 1080),
    );
    form.field(&MediaField::audio("audio").label("Audio"));
    form.field(&MediaField::video("video").label("Video"));
    form.field(
        &BinaryField::new("binary")
            .label("Binary, 1 MB, meant for a database column")
            .max_size(FileSize::mb(1).as_bytes()),
    );
    form.field(&FileField::document("document_readonly").label("Document, readonly"));
    form.field(&FileField::document("document_disabled").label("Document, disabled"));

    form.field_readonly("document_readonly", true)
        .field_disabled("document_disabled", true);
}

fn color_fields(form: &mut Forms) {
    form.field(
        &ColorField::new("color")
            .label("Color, required, initial value")
            .default_color("#dc4c3d")
            .required(),
    );
    form.field(&ColorField::new("color_empty").label("Color, no value"));
    form.field(
        &ColorField::new("color_readonly")
            .label("Color, readonly")
            .default_color("#3ddc97"),
    );
    form.field(
        &ColorField::new("color_disabled")
            .label("Color, disabled")
            .default_color("#3ddc97"),
    );

    form.field_readonly("color_readonly", true)
        .field_disabled("color_disabled", true);
}

fn special_fields(form: &mut Forms) {
    form.field(
        &SlugField::new("slug")
            .label("Slug, required")
            .placeholder("my-page")
            .required(),
    );
    form.field(
        &SlugField::new("slug_unicode")
            .label("Slug, accented letters accepted, initial value")
            .allow_unicode(),
    );
    form.field(&SlugField::new("slug_readonly").label("Slug, readonly"));
    form.field(&SlugField::new("slug_disabled").label("Slug, disabled"));
    form.field(
        &UUIDField::new("uuid")
            .label("UUID")
            .placeholder("550e8400-e29b-41d4-a716-446655440000"),
    );
    form.field(
        &JSONField::new("json")
            .label("JSON, 5 rows")
            .placeholder(r#"{"key": "value"}"#)
            .rows(5),
    );
    form.field(
        &JSONField::new("json_readonly")
            .label("JSON, readonly, initial value")
            .rows(5),
    );
    form.field(
        &JSONField::new("json_disabled")
            .label("JSON, disabled, initial value")
            .rows(5),
    );
    form.field(
        &IPAddressField::new("ip")
            .label("IP address")
            .placeholder("192.0.2.1"),
    );
    form.field(
        &IPAddressField::new("ipv4")
            .label("IPv4 address")
            .placeholder("192.0.2.1")
            .ipv4_only(),
    );
    form.field(
        &IPAddressField::new("ipv6")
            .label("IPv6 address")
            .placeholder("2001:db8::1")
            .ipv6_only(),
    );

    form.add_value("slug_unicode", "été-2026");
    form.add_value("slug_readonly", "runique");
    form.add_value("slug_disabled", "runique");
    form.add_value("json_readonly", r#"{"framework": "Runique"}"#);
    form.add_value("json_disabled", r#"{"framework": "Runique"}"#);
    form.field_readonly("slug_readonly", true)
        .field_disabled("slug_disabled", true)
        .field_readonly("json_readonly", true)
        .field_disabled("json_disabled", true);
}

const FRENCH_LABELS: &[(&str, &str)] = &[
    (FORM_ERROR, "Ajouter une erreur au formulaire lui-même"),
    (ERROR_ON_EVERY_FIELD, "Mettre tous les champs en erreur"),
    ("text", "Texte, requis, de 3 à 40 caractères"),
    ("text_initial", "Texte, valeur initiale"),
    ("text_readonly", "Texte, en lecture seule, avec son message"),
    ("text_disabled", "Texte, désactivé, avec son message"),
    ("email", "Email"),
    ("password", "Mot de passe, jamais réaffiché"),
    ("url", "URL"),
    ("phone", "Téléphone"),
    ("textarea", "Zone de texte, requise, 4 lignes"),
    ("textarea_readonly", "Zone de texte, en lecture seule"),
    ("textarea_disabled", "Zone de texte, désactivée"),
    ("richtext", "Texte enrichi, nombre de lignes par défaut"),
    ("integer", "Entier, requis, de 1 à 10"),
    ("integer_readonly", "Entier, en lecture seule"),
    ("integer_disabled", "Entier, désactivé"),
    ("float", "Nombre à virgule, 0 ou plus"),
    (
        "decimal",
        "Décimal, de 0,5 à 999,99, 2 chiffres après la virgule",
    ),
    ("percent", "Pourcentage, valeur initiale"),
    ("percent_bounds", "Pourcentage, de 5 à 50"),
    ("range", "Curseur, de 10 à 100, par pas de 5"),
    ("boolean", "Case décochée"),
    ("boolean_required", "Case requise"),
    ("boolean_checked", "Case cochée au départ"),
    ("boolean_readonly", "Case en lecture seule"),
    ("boolean_disabled", "Case désactivée"),
    ("boolean_radio", "Bouton radio seul"),
    ("checkbox", "Plusieurs choix, requis"),
    ("checkbox_initial", "Plusieurs choix, deux cochés au départ"),
    ("checkbox_readonly", "Plusieurs choix, en lecture seule"),
    ("checkbox_disabled", "Plusieurs choix, désactivés"),
    ("radio", "Un choix, requis"),
    ("radio_initial", "Un choix, valeur initiale"),
    ("radio_readonly", "Un choix, en lecture seule"),
    ("radio_disabled", "Un choix, désactivé"),
    ("select", "Liste, requise, avec un texte indicatif"),
    ("select_initial", "Liste, valeur initiale"),
    ("select_multiple", "Liste multiple, deux choix au départ"),
    ("select_readonly", "Liste, en lecture seule"),
    ("select_disabled", "Liste, désactivée"),
    ("date", "Date, requise, de 2020 à 2030"),
    ("date_readonly", "Date, en lecture seule"),
    ("date_disabled", "Date, désactivée"),
    ("time", "Heure, de 08:00 à 18:00"),
    ("datetime", "Date et heure, valeur initiale, de 2020 à 2030"),
    ("duration", "Durée, de 60 à 3600 secondes"),
    ("duration_free", "Durée, sans borne"),
    ("document", "Document, requis, 2 Mo"),
    ("any_file", "Fichier quelconque, taille par défaut"),
    ("any_file_kb", "Fichier quelconque, 300 Ko"),
    ("any_file_bytes", "Fichier quelconque, 512 octets"),
    ("documents", "Plusieurs documents, 3 au plus"),
    ("image", "Image, 1920 × 1080 au plus"),
    ("audio", "Audio"),
    ("video", "Vidéo"),
    ("binary", "Binaire, 1 Mo, prévu pour une colonne de la base"),
    ("document_readonly", "Document, en lecture seule"),
    ("document_disabled", "Document, désactivé"),
    ("color", "Couleur, requise, valeur initiale"),
    ("color_empty", "Couleur, sans valeur"),
    ("color_readonly", "Couleur, en lecture seule"),
    ("color_disabled", "Couleur, désactivée"),
    ("slug", "Slug, requis"),
    (
        "slug_unicode",
        "Slug, lettres accentuées acceptées, valeur initiale",
    ),
    ("slug_readonly", "Slug, en lecture seule"),
    ("slug_disabled", "Slug, désactivé"),
    ("uuid", "UUID"),
    ("json", "JSON, 5 lignes"),
    ("json_readonly", "JSON, en lecture seule, valeur initiale"),
    ("json_disabled", "JSON, désactivé, valeur initiale"),
    ("ip", "Adresse IP"),
    ("ipv4", "Adresse IPv4"),
    ("ipv6", "Adresse IPv6"),
];
