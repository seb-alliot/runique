//! Tests : forms/form/renderer.rs
//! Couvre : FormRenderer::new, add_js (validation des chemins JS),
//!          render_field (sans tera pour les tests unitaires)

use std::sync::Arc;

use tera::Tera;

use crate::helpers::tera::component;

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn make_renderer() -> runique::forms::form::renderer::FormRenderer {
    let tera = Arc::new(Tera::default());
    runique::forms::form::renderer::FormRenderer::new(tera)
}

fn add_text_component(tera: &mut Tera) {
    let text = component(
        "form.component.text",
        "field",
        "<input name=\"{{ field.name }}\">",
    );
    tera.add_raw_template("form.component.text", &text).unwrap();
}

fn make_renderer_with_templates() -> runique::forms::form::renderer::FormRenderer {
    let mut tera = Tera::default();
    // Ajouter un template js_files minimal pour tester render_js
    tera.add_raw_template(
        "js_files.html",
        "{% for f in js_files %}<script src=\"{{ f }}\"></script>{% endfor %}",
    )
    .unwrap();
    // Ajouter le composant du champ texte pour render_field via TextField
    add_text_component(&mut tera);
    tera.add_raw_template(
        "csrf.html",
        "<input type=\"hidden\" name=\"csrf_token\" value=\"{{ field.value }}\">",
    )
    .unwrap();
    runique::forms::form::renderer::FormRenderer::new(Arc::new(tera))
}

fn make_renderer_with_error_template() -> runique::forms::form::renderer::FormRenderer {
    let mut tera = Tera::default();
    tera.autoescape_on(vec!["html", "xml"]);
    runique::templates::register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/runique/static".to_string(),
        "/runique/media".to_string(),
        runique::aliases::new_registry(),
    );
    tera.add_raw_template(
        "form.component.errors",
        &runique::templates::preprocess::preprocess(include_str!(
            "../../templates/form/component/errors.html"
        )),
    )
    .unwrap();
    add_text_component(&mut tera);
    runique::forms::form::renderer::FormRenderer::new(Arc::new(tera))
}

// ═══════════════════════════════════════════════════════════════
// Création
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_form_renderer_new_js_files_vide() {
    let renderer = make_renderer();
    assert!(renderer.js_files.is_empty());
}

// ═══════════════════════════════════════════════════════════════
// add_js — chemins valides
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_add_js_fichier_valide() {
    let mut renderer = make_renderer();
    renderer.add_js(&["components/datepicker.js"]);
    assert_eq!(renderer.js_files.len(), 1);
    assert_eq!(renderer.js_files[0], "components/datepicker.js");
}

#[test]
fn test_add_js_plusieurs_fichiers_valides() {
    let mut renderer = make_renderer();
    renderer.add_js(&["a.js", "b.js", "c.js"]);
    assert_eq!(renderer.js_files.len(), 3);
}

#[test]
fn test_add_js_fichier_sous_dossier() {
    let mut renderer = make_renderer();
    renderer.add_js(&["assets/js/form.js"]);
    assert_eq!(renderer.js_files.len(), 1);
}

// ═══════════════════════════════════════════════════════════════
// add_js — chemins invalides (doivent être ignorés)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_add_js_sans_extension_js_ignore() {
    let mut renderer = make_renderer();
    renderer.add_js(&["fichier.css"]);
    assert!(
        renderer.js_files.is_empty(),
        "Un fichier .css doit être ignoré"
    );
}

#[test]
fn test_add_js_chemin_absolu_ignore() {
    let mut renderer = make_renderer();
    renderer.add_js(&["/absolute/path.js"]);
    assert!(
        renderer.js_files.is_empty(),
        "Les chemins absolus doivent être ignorés"
    );
}

#[test]
fn test_add_js_chemin_absolu_backslash_ignore() {
    let mut renderer = make_renderer();
    renderer.add_js(&["\\absolute\\path.js"]);
    assert!(
        renderer.js_files.is_empty(),
        "Les chemins avec \\ absolu doivent être ignorés"
    );
}

#[test]
fn test_add_js_traversal_ignore() {
    let mut renderer = make_renderer();
    renderer.add_js(&["../secret.js"]);
    assert!(
        renderer.js_files.is_empty(),
        "Le path traversal ../ doit être ignoré"
    );
}

#[test]
fn test_add_js_traversal_milieu_ignore() {
    let mut renderer = make_renderer();
    renderer.add_js(&["assets/../secret.js"]);
    assert!(
        renderer.js_files.is_empty(),
        "Le path traversal dans le chemin doit être ignoré"
    );
}

#[test]
fn test_add_js_melange_valide_invalide() {
    let mut renderer = make_renderer();
    renderer.add_js(&["valid.js", "/invalid.js", "../evil.js", "also_valid.js"]);
    assert_eq!(
        renderer.js_files.len(),
        2,
        "Seuls les fichiers valides doivent être ajoutés"
    );
    assert!(renderer.js_files.contains(&"valid.js".to_string()));
    assert!(renderer.js_files.contains(&"also_valid.js".to_string()));
}

#[test]
fn test_add_js_liste_vide() {
    let mut renderer = make_renderer();
    renderer.add_js(&[]);
    assert!(renderer.js_files.is_empty());
}

// ═══════════════════════════════════════════════════════════════
// render — erreurs globales sans tera
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_render_sans_champs_ni_erreurs() {
    use indexmap::IndexMap;
    let renderer = make_renderer();
    let fields = IndexMap::new();
    let result = renderer.render(&fields, &[]);
    // Sans champs ni erreurs, le rendu doit réussir (chaîne vide ou minimale)
    assert!(result.is_ok());
}

#[test]
fn test_render_avec_erreurs_globales() {
    use indexmap::IndexMap;
    let renderer = make_renderer_with_error_template();
    let fields = IndexMap::new();
    let errors = vec!["Erreur globale".to_string()];
    let result = renderer.render(&fields, &errors);
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("Erreur globale"));
}

#[test]
fn test_render_plusieurs_erreurs_globales() {
    use indexmap::IndexMap;
    let renderer = make_renderer_with_error_template();
    let fields = IndexMap::new();
    let errors = vec!["Erreur 1".to_string(), "Erreur 2".to_string()];
    let result = renderer.render(&fields, &errors);
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("Erreur 1"));
    assert!(html.contains("Erreur 2"));
}

#[test]
fn test_render_erreur_globale_echappee() {
    use indexmap::IndexMap;
    let renderer = make_renderer_with_error_template();
    let fields = IndexMap::new();
    let errors = vec![r#"<script>alert("x")</script> & co"#.to_string()];
    let html = renderer.render(&fields, &errors).unwrap();
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&amp; co"));
}

#[test]
fn test_render_erreur_globale_texte_simple_intact() {
    use indexmap::IndexMap;
    let renderer = make_renderer_with_error_template();
    let fields = IndexMap::new();
    let errors = vec!["Valeur déjà prise".to_string()];
    let html = renderer.render(&fields, &errors).unwrap();
    assert!(html.contains(r#"<div class="form-error">Valeur déjà prise</div>"#));
}

#[test]
fn test_render_feuille_erreurs_chargee_si_erreur_globale() {
    use indexmap::IndexMap;
    let renderer = make_renderer_with_error_template();
    let fields = IndexMap::new();
    let html = renderer.render(&fields, &["x".to_string()]).unwrap();
    assert!(html.contains("/runique/static/css/forms.css"));
}

#[test]
fn test_render_feuille_erreurs_chargee_si_erreur_de_champ() {
    use indexmap::IndexMap;
    use runique::forms::{fields::TextField, traits::form_field::FormField};
    let renderer = make_renderer_with_error_template();
    let mut field = TextField::text("title");
    field.set_error("invalide".to_string());
    let mut fields: runique::aliases::FieldsMap = IndexMap::new();
    fields.insert("title".to_string(), Box::new(field));
    let html = renderer.render(&fields, &[]).unwrap();
    assert!(html.contains("/runique/static/css/forms.css"));
}

#[test]
fn test_render_sans_erreur_pas_de_feuille() {
    use indexmap::IndexMap;
    use runique::forms::fields::TextField;
    let renderer = make_renderer_with_error_template();
    let mut fields: runique::aliases::FieldsMap = IndexMap::new();
    fields.insert("title".to_string(), Box::new(TextField::text("title")));
    let html = renderer.render(&fields, &[]).unwrap();
    assert!(!html.contains("forms.css"));
    assert!(!html.contains("form-error"));
}

// ═══════════════════════════════════════════════════════════════
// render_field — rendu d'un champ individuel
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_render_field_avec_template_valide() {
    use runique::forms::fields::TextField;
    let renderer = make_renderer_with_templates();
    let field = TextField::text("username");
    let result = renderer.render_field(&field);
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("username"));
}

#[test]
fn test_render_field_sans_template_retourne_erreur() {
    use runique::forms::fields::TextField;
    // make_renderer() n'a pas le composant du champ texte
    let renderer = make_renderer();
    let field = TextField::text("champ");
    let result = renderer.render_field(&field);
    // Doit retourner une erreur car le composant est manquant
    assert!(result.is_err());
}

// ═══════════════════════════════════════════════════════════════
// render_js — avec des fichiers JS
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_render_avec_js_files_et_template() {
    use indexmap::IndexMap;
    let mut renderer = make_renderer_with_templates();
    renderer.add_js(&["form.js", "datepicker.js"]);

    let fields = IndexMap::new();
    let result = renderer.render(&fields, &[]);
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("form.js"));
    assert!(html.contains("datepicker.js"));
}

#[test]
fn test_render_js_sans_template_retourne_erreur() {
    // make_renderer() n'a pas de template js_files
    let mut renderer = make_renderer();
    renderer.add_js(&["script.js"]);

    use indexmap::IndexMap;
    let fields = IndexMap::new();
    let result = renderer.render(&fields, &[]);
    // Doit échouer car le template js_files est absent
    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .contains("Missing template: js_files.html")
    );
}

#[test]
fn test_render_avec_champ_et_js() {
    use indexmap::IndexMap;
    use runique::forms::fields::TextField;

    let mut renderer = make_renderer_with_templates();
    renderer.add_js(&["ui.js"]);

    let field = TextField::text("nom");
    let mut fields: indexmap::IndexMap<
        String,
        Box<dyn runique::forms::traits::form_field::FormField>,
    > = IndexMap::new();
    fields.insert("nom".to_string(), Box::new(field));

    let result = renderer.render(&fields, &[]);
    assert!(result.is_ok());
    let html = result.unwrap();
    assert!(html.contains("ui.js"));
    assert!(html.contains("nom"));
}

// ═══════════════════════════════════════════════════════════════
// render — le bloc JS est émis APRÈS les champs (dernière position)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_render_js_emis_apres_les_champs() {
    use indexmap::IndexMap;
    use runique::forms::fields::TextField;

    let mut renderer = make_renderer_with_templates();
    renderer.add_js(&["ui.js"]);

    let mut fields: indexmap::IndexMap<
        String,
        Box<dyn runique::forms::traits::form_field::FormField>,
    > = IndexMap::new();
    fields.insert("nom".to_string(), Box::new(TextField::text("nom")));

    let html = renderer.render(&fields, &[]).unwrap();

    let pos_field = html.find("<input").expect("champ rendu");
    let pos_script = html.find("<script").expect("script rendu");
    assert!(
        pos_script > pos_field,
        "Le <script> doit venir APRÈS le champ. HTML: {}",
        html
    );
}

// ═══════════════════════════════════════════════════════════════
// render_js — nonce CSP injecté dans la balise
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_render_js_inclut_le_nonce_csp() {
    use indexmap::IndexMap;

    let mut tera = Tera::default();
    // Réplique du template interne js.html : nonce conditionnel + filtre static.
    tera.add_raw_template(
        "js_files.html",
        "{% for f in js_files %}<script {% if csp_nonce is defined %}nonce=\"{{ csp_nonce }}\"{% endif %} src=\"{{ f }}\" defer></script>{% endfor %}",
    )
    .unwrap();

    let mut renderer = runique::forms::form::renderer::FormRenderer::new(Arc::new(tera));
    renderer.set_nonce("n0nc3-xyz");
    renderer.add_js(&["form.js"]);

    let html = renderer.render(&IndexMap::new(), &[]).unwrap();
    assert!(
        html.contains(r#"nonce="n0nc3-xyz""#),
        "Le nonce CSP doit apparaître dans la balise script. HTML: {}",
        html
    );
    assert!(html.contains("form.js"));
}

// ═══════════════════════════════════════════════════════════════
// render_js — vrai template interne (pas une copie tapée à la main),
// et ordre de rendu des fichiers JS
// ═══════════════════════════════════════════════════════════════
//
// Les tests ci-dessus (`test_render_js_inclut_le_nonce_csp`,
// `test_render_js_sans_nonce_pas_d_attribut`) répliquent le contenu de
// `runique/templates/asset/js.html` à la main — un drift entre la copie et le
// vrai fichier passerait inaperçu. Celui-ci charge le vrai contenu via
// `SIMPLE_TEMPLATES` (le même `include_str!` que `RuniqueEngine` utilise au
// démarrage) et enregistre le vrai filtre `static`, pour vérifier le résultat
// réellement produit — pas une reconstruction supposée équivalente.

#[test]
fn test_render_js_vrai_template_interne_ordre_et_nonce() {
    use indexmap::IndexMap;
    use runique::templates::constants::{ERROR_CORPS, SIMPLE_TEMPLATES};

    let mut tera = Tera::default();
    // Filtres d'abord : Tera 2 valide les filtres/fonctions au moment où les
    // templates sont ajoutés (même raison que `add_raw_templates` en un seul
    // lot pour `{% include %}`/`{% extends %}` — cf. commentaire de
    // `load_internal_templates`), donc `static`/`runique_static` doivent déjà
    // être enregistrés avant `add_raw_templates`.
    runique::templates::filters::assets::register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/static".to_string(),
        "/media".to_string(),
        std::sync::Arc::new(std::sync::RwLock::new(std::collections::HashMap::new())),
    );
    // `SIMPLE_TEMPLATES` inclut `debug.html`, qui `{% include %}` les partiels
    // de `ERROR_CORPS` — les deux doivent être ajoutés dans le même lot, sinon
    // le lot entier échoue (même s'ils sont sans rapport avec `js_files.html`).
    let templates: Vec<(&str, String)> = SIMPLE_TEMPLATES
        .iter()
        .chain(ERROR_CORPS.iter())
        .map(|(name, content)| (*name, runique::templates::preprocess::preprocess(content)))
        .collect();
    tera.add_raw_templates(templates)
        .expect("le vrai js_files.html (+ dépendances internes) doit charger");

    let mut renderer = runique::forms::form::renderer::FormRenderer::new(Arc::new(tera));
    renderer.set_nonce("n0nc3-xyz");
    // Ordre volontairement non-alphabétique : si le rendu triait ou
    // mélangeait, ce test le détecterait — l'ordre attendu est l'ordre de
    // déclaration, pas un autre.
    renderer.add_js(&["c.js", "a.js", "b.js"]);

    let html = renderer
        .render(&IndexMap::new(), &[])
        .expect("le vrai template js_files.html doit rendre sans erreur — Bug I");

    assert!(
        html.contains(r#"nonce="n0nc3-xyz""#),
        "le nonce doit apparaître avec le vrai template. HTML: {html}"
    );

    let pos_c = html.find("c.js").expect("c.js rendu");
    let pos_a = html.find("a.js").expect("a.js rendu");
    let pos_b = html.find("b.js").expect("b.js rendu");
    assert!(
        pos_c < pos_a && pos_a < pos_b,
        "les fichiers JS doivent être rendus dans l'ordre de déclaration (c, a, b), pas trié ni mélangé. HTML: {html}"
    );
}

fn real_js_template(hashes: &[(&str, &str)]) -> runique::forms::form::renderer::FormRenderer {
    let mut tera = Tera::default();
    tera.autoescape_on(vec!["html", "xml"]);
    runique::templates::register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/runique/static".to_string(),
        "/runique/media".to_string(),
        runique::aliases::new_registry(),
    );
    let hashes = hashes
        .iter()
        .map(|(file, hash)| (file.to_string(), hash.to_string()))
        .collect();
    runique::templates::filters::assets::register_integrity_filter(&mut tera, hashes);
    tera.add_raw_template(
        "js_files.html",
        include_str!("../../templates/asset/js.html"),
    )
    .unwrap();
    runique::forms::form::renderer::FormRenderer::new(Arc::new(tera))
}

#[test]
fn a_form_script_with_a_known_file_carries_its_integrity() {
    let mut renderer = real_js_template(&[("js/a.js", "sha384-abc")]);
    renderer.add_js(&["js/a.js"]);

    let html = renderer.render(&indexmap::IndexMap::new(), &[]).unwrap();
    assert!(
        html.contains(r#"integrity="sha384-abc" crossorigin="anonymous""#),
        "{html}"
    );
}

/// Each file gets its own hash, and one with none gets no attribute at all: an
/// empty `integrity` would mean nothing, another file's would block the script.
#[test]
fn a_form_script_only_gets_the_hash_of_its_own_file() {
    let mut renderer = real_js_template(&[("js/a.js", "sha384-aaa"), ("js/b.js", "sha384-bbb")]);
    renderer.add_js(&["js/b.js", "js/unknown.js"]);

    let html = renderer.render(&indexmap::IndexMap::new(), &[]).unwrap();
    assert!(html.contains("sha384-bbb"), "{html}");
    assert!(!html.contains("sha384-aaa"), "{html}");
    assert_eq!(html.matches("integrity=").count(), 1, "{html}");
    assert_eq!(html.matches("crossorigin=").count(), 1, "{html}");
    assert!(html.contains("js/unknown.js"), "{html}");
}

#[test]
fn test_render_js_sans_nonce_pas_d_attribut() {
    use indexmap::IndexMap;

    let mut tera = Tera::default();
    tera.add_raw_template(
        "js_files.html",
        "{% for f in js_files %}<script {% if csp_nonce is defined %}nonce=\"{{ csp_nonce }}\"{% endif %} src=\"{{ f }}\" defer></script>{% endfor %}",
    )
    .unwrap();

    // Pas de set_nonce → l'attribut nonce ne doit pas apparaître.
    let mut renderer = runique::forms::form::renderer::FormRenderer::new(Arc::new(tera));
    renderer.add_js(&["form.js"]);

    let html = renderer.render(&IndexMap::new(), &[]).unwrap();
    assert!(
        !html.contains("nonce="),
        "Sans nonce, pas d'attribut. HTML: {}",
        html
    );
    assert!(html.contains("form.js"));
}

/// Tera with the text component alone, as Runique loads it.
fn text_component_tera() -> Arc<Tera> {
    let mut tera = Tera::default();
    tera.autoescape_on(vec!["html", "xml"]);
    runique::templates::register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/runique/static".to_string(),
        "/runique/media".to_string(),
        runique::aliases::new_registry(),
    );
    tera.add_raw_template(
        "form.component.text",
        &runique::templates::preprocess::preprocess(include_str!(
            "../../templates/form/component/text.html"
        )),
    )
    .unwrap();
    Arc::new(tera)
}

/// Text in a `<textarea>` is decoded once by the browser: the value is escaped
/// once, so the editor gets back exactly what was stored, `&lt;` included.
#[test]
fn a_richtext_value_comes_back_in_its_textarea_exactly() {
    let tera = text_component_tera();
    let render = |value: &str| {
        use runique::forms::traits::form_field::FormField;
        let mut field = runique::forms::fields::TextField::richtext("body");
        field.set_value(value);
        field.base.form_name = Some("f");
        field.render(&tera).unwrap()
    };

    let html = render("<p>&lt;b&gt;x</p>");
    assert!(html.contains(">&lt;p&gt;&amp;lt;b&amp;gt;x&lt;"), "{html}");
    assert!(!html.contains("<p>&lt;b&gt;x</p>"), "{html}");

    let html = render("<p>bonjour</p>");
    assert!(html.contains(">&lt;p&gt;bonjour&lt;"), "{html}");
}

/// Nothing is removed from a plain text value: the escaping is what keeps it
/// from closing its `<textarea>`.
#[test]
fn a_plaintext_value_is_escaped_in_its_textarea() {
    use runique::forms::traits::form_field::FormField;
    let mut field = runique::forms::fields::TextField::plaintext("body");
    field.set_value("</textarea><script>x</script>");
    field.base.form_name = Some("f");
    let html = field.render(&text_component_tera()).unwrap();
    assert!(html.contains("<textarea"), "{html}");
    assert!(html.contains("&lt;script&gt;x"), "{html}");
    assert!(!html.contains("<script>"), "{html}");
    assert_eq!(html.matches("</textarea>").count(), 1, "{html}");
}

// ═══════════════════════════════════════════════════════════════
// Écrits depuis les survivants cargo-mutants (2026-12-04) : la feuille
// d'erreurs est cherchée par son nom exact, ni plus ni moins.
// ═══════════════════════════════════════════════════════════════

fn renderer_with_only(
    template: &str,
    source: &str,
) -> runique::forms::form::renderer::FormRenderer {
    let mut tera = Tera::default();
    tera.add_raw_template(template, source).unwrap();
    runique::forms::form::renderer::FormRenderer::new(Arc::new(tera))
}

#[test]
fn test_render_erreurs_avec_pour_seul_composant_errors() {
    use indexmap::IndexMap;
    let renderer = renderer_with_only(
        "form.component.errors",
        &component(
            "form.component.errors",
            "errors",
            "{% for error in errors %}[{{ error }}]{% endfor %}",
        ),
    );
    let fields = IndexMap::new();
    let html = renderer
        .render(&fields, &["Erreur A".to_string(), "Erreur B".to_string()])
        .expect("the only component is the one asked for");
    assert_eq!(html, "[Erreur A][Erreur B]");
}

#[test]
fn test_render_erreurs_sans_le_composant_malgre_d_autres() {
    use indexmap::IndexMap;
    for other in ["form.component.error", "errors", "form.component.text"] {
        let renderer = renderer_with_only(other, &component(other, "", "x"));
        let fields = IndexMap::new();
        let err = renderer
            .render(&fields, &["Erreur".to_string()])
            .expect_err("form.component.errors is missing");
        assert_eq!(
            err,
            runique::translation::tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &["form.component.errors"]
            )
            .to_string(),
            "{other}"
        );
    }
}
