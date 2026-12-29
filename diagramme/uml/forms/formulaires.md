# UML — Formulaires (Forms, champs, ModelForm, Prisme)

## Forms + hiérarchie de champs

[`runique/src/forms/form/mod.rs`](../../../runique/src/forms/form/mod.rs),
[`form_field.rs`](../../../runique/src/forms/traits/form_field.rs), [`field_config.rs`](../../../runique/src/forms/config/field_config.rs), [`generic.rs`](../../../runique/src/forms/fields/generic.rs)

```mermaid
classDiagram
    class Forms {
        -FieldsMap fields
        +Vec~String~ errors
        +String session_csrf_token
        -Option~FormRenderer~ renderer
        -bool submitted
        -bool validated
        ~StrMap path_params
        ~bool force_invalid
        ~Option~String~ honeypot_field_name
        ~SaveMode save_mode
        ~Option~&str~ name
        ~StrMap code_values  « add_value hors champ »
        ~Option~u64~ server_upload_cap
        -Option~String~ csp_nonce
        +field(f) / field_generic(f) / field_choices(name, label, choices)
        -insert_field(f)
        +fields() &FieldsMap
        +field_mut(name) Option~&mut Box~dyn FormField~~
        +fields_mut() Iterator
        +field_label(name, v) &mut Self
        +field_placeholder(name, v) &mut Self
        +field_required/readonly/disabled(name, b) &mut Self
        +field_attr(name, k, v) &mut Self
        +field_max_size(name, size) Result
        +fill(data, method)
        +finalize() [async] / is_valid() [async] / render()
        +add_value / clear_values / has_errors / errors
        +add_js(files) / set_csp_nonce(nonce)
        +publish_uploads() / rollback_uploads() / complete_uploads() [async]
        +is_submitted / is_save_allowed
        ~set_name / set_honeypot / set_path_params / cap_uploads_to_server
        ~sent_by(request) bool
        ~keep_submitted_if(sent)
    }
    class FormField {
        <<trait, async_trait>>
        +get_field_config() / get_field_config_mut()
        +name()/label()/placeholder()/value()/field_type()
        +component_name() &str
        +set_label()/set_placeholder()/set_value()/set_error()…
        +set_required/set_readonly/set_disabled / is_locked()
        +validate() bool [async]
        +finalize() [async, défaut no-op]
        +render() / render_template() / base_context() Context
        +is_password() bool
        +model_max_size() / cap_max_size / set_max_size_bounded(size) Result
        +apply_column_type(type) / column_type() / accepts_column
        +publish_uploads / rollback_uploads / complete_uploads [async]
        +to_json_value() / to_json_meta() …
    }
    class GenericField {
        +GeneratedField field
    }
    class GeneratedField {
        <<enum>>
        Text(TextField)
        Numeric(NumericField)
        File(FileField)
        Media(MediaField)
        Binary(BinaryField)
        Boolean / Choice / Radio / Checkbox
        Date / Time / DateTime / Duration
        Color / Slug / UUID / JSON / IPAddress / Hidden
    }
    Forms "1" o-- "*" GenericField : FieldsMap
    GenericField "1" *-- "1" GeneratedField
    GenericField ..|> FormField
    GeneratedField ..> FileField
    GeneratedField ..> MediaField
    FileField ..|> FormField
    MediaField ..|> FormField
    TextField ..|> FormField
```

## Pipeline form & traits de définition

```mermaid
classDiagram
    class FormAccess {
        <<trait>>
        +register_fields(form)*
        +from_form(form) Self*
        +forms() / forms_mut()*
    }
    class RuniqueForm {
        <<trait, async_trait>>
        +customize(form) [défaut no-op, statique]
        +allow_get(request) bool [défaut false — sécurité, opt-in]
        +allow_post(request) bool [défaut is_submitted()]
        +label/placeholder/required/readonly/disabled/attr/max_size(name,..)
        +add_value(name, v) / clear()
        +cleaned~T~(name) / cleaned_enum / cleaned_enums
        +clean_field(name) / clean() [async]
        +is_submitted() / is_valid() [async] / database_error(err)
    }
    class ValidationForm~F~ {
        -F form
        +try_form(form, request)$ Result~Self,F~
        +into_form() F
        +database_error(err)
        +save(db) Result~F,F~ [F: FormEntity]
        +delete(db) Result~F,F~ [F: FormEntity]
    }
    class DbWrite {
        <<trait scellé>>
        +as_adb() Option~ADb~
    }
    class ModelForm {
        <<trait>>
        +schema() ModelSchema*
        +fields() Option~&[&str]~
        +exclude() Option~&[&str]~
        +model_register_fields(form)
        +enforce_schema_limits(form)
    }
    class FileField {
        +FieldConfig base
        +FileType field_type
        +Upload upload
        +document(name)$ / any(name)$
        +upload_to / upload_to_env / max_size / max_files / replace / allowed_extensions
    }
    RuniqueForm ..> Forms
    ModelForm ..> ModelSchema : schema().fill_form()
    RuniqueForm --|> FormAccess
    ModelForm ..> FormAccess : register_fields généré
    ValidationForm~F~ ..> DbWrite : connexion ou transaction
    ValidationForm~F~ o-- F : Deref (lecture seule)
    ValidationForm~F~ ..> RuniqueForm : borne de F
```

Flux de construction d'un `#[form(schema=…)]` :
`request.form(nom)` → `build_form` → `register_fields` → `model_register_fields` →
`ModelSchema::fill_form` → `ColumnDef::to_form_field` (recrée chaque champ) →
**`Self::customize(form)`** → `ModelSchema::enforce_limits` (`apply_column_type` en dernier) →
`set_name` + nonce + paramètres d'URL → `fill(raw)` seulement si le nom revient → `validate`.

La clé primaire n'est jamais un champ : exclue par `fill_form` sans liste blanche, refusée à la
compilation dans `fields = [...]` (via `Schema::PRIMARY_KEY`, voir
[../derive_form/proc-macro.md](../derive_form/proc-macro.md)) — avant, elle compilait puis
`fill_form` paniquait à chaque requête.

`FormAccess` est généré par `#[form]`. Les anciens `build`/`build_with_data` n'existent plus ;
`build_form` est `pub(crate)` ; en test : `build_form_for_test(tera, token, nom)`.

Flux `ValidationForm<F>::try_form(form, request)` (remplace le boilerplate
`if request.is_post() && form.is_valid() {...} else {...}` désormais **supprimé**) :
`sent_by(request)` puis `keep_submitted_if(sent)` → dispatch `allow_get`/`allow_post` selon
`request.method.is_safe()` → si le nom n'est pas revenu ou si le dispatch répond `false`, retour
`Err(form)` **sans validation** (pas d'erreur de champ posée) → sinon `form.is_valid().await` →
`Ok(ValidationForm(form))` ou `Err(form)` (erreurs déjà peuplées par `is_valid()`).
`save`/`delete`/`into_form()` ne sont atteignables qu'après un `Ok` : impossible d'agir sur un
form non validé (garantie de type, pas seulement runtime).

Écriture : `save(&db)` et `delete(&db)` prennent la connexion ou une transaction de
`request.db_atomic()`. La ligne vient de l'URL (`{<nom>_<clé>}`, sinon `{<clé>}`, sinon création).
Une route `admin` passe par `save_as` (la porte) et refuse une transaction
(`RefusalReason::InTransaction`). Séquence : [../../flux/requete-csrf-upload.md](../../flux/requete-csrf-upload.md).

`cleaned::<T>(nom)` lit la valeur par la colonne du champ quand il en a une, sinon par `T`.
Sans champ de ce nom, ou si le champ est vide, il rend `None` : ni l'URL ni le modèle ne sont lus.

Valeurs posées par le code : `add_value(nom, v)` sur un **champ** remplit le champ ; sur un
nom qui **n'est pas un champ**, la valeur va dans `code_values`. `save` (via `changes`) écrit
une `code_values` quand son nom est une colonne de l'entité, convertie au type de la colonne
(`""` = NULL) ; sinon elle est ignorée. Le visiteur ne peut jamais l'envoyer, ce n'est pas un
champ. Un champ verrouillé (`readonly` / `disabled`) n'est plus rempli depuis la requête :
il garde la valeur du code et n'est jamais écrit.

Ajout d'un champ : `field`, `field_generic` et `field_choices` passent par `insert_field`, qui donne
au champ le nom du formulaire, le nonce CSP et la limite d'envoi du serveur, même après
`request.form`. `field_choices` reprend tout le `FieldConfig` du champ remplacé, sauf son type, son
composant et son libellé.

`fields` est privé : `fields()` lit, `field_mut(nom)` et `fields_mut()` modifient, sans ajouter ni
retirer de champ. Les deux dernières rendent `&mut Box<dyn FormField>` : le code peut remplacer le
champ entier, qui ne passe alors pas par `insert_field`.

Champ absent d'un POST (`unsent_value`) : `"false"` pour une case ou un radio seul, vide pour un
groupe ou une liste multiple. Un champ verrouillé garde sa valeur.

## Anomalies / flux suspects

### 🟡 F1 — `customize` câblé seulement sur l'arm `(model)` — ✅ VÉRIFIÉ (voulu)
Le hook `customize` n'est appelé que dans le `register_fields` généré par
`impl_form_access!(model)`. **C'est voulu** : `customize` ne sert qu'aux forms générés depuis
un modèle ; un form écrit à la main (bras `()`) gère ses champs directement.
**Bug corrigé au passage (2.1.21)** : l'arm `(model)` était **dupliqué** dans la macro (2ᵉ copie
sans l'appel `customize`, inatteignable car `macro_rules!` prend le 1ᵉ match) → doublon mort supprimé.

### 🟡 F2 — `max_size` du modèle vs override de form — ✅ VÉRIFIÉ clean
**Vérifié (2.1.21).** Le modèle pose le plafond (`model_max_size`), l'override de form passe par
`Forms::field_max_size` → `set_max_size_bounded` → `apply_max_size_bounded` qui **rejette si
l'override dépasse le plafond modèle**. Les deux chemins sont réconciliés (pas en concurrence) :
override possible vers le bas, jamais au-dessus du plafond. Pas de divergence.

### 🟠 F3 — `force_invalid` / honeypot : ordre vs `fill`/`validate` — ✅ VÉRIFIÉ clean
**Vérifié (2.1.21).** `force_invalid` est posé à la construction du form (honeypot + CSRF)
**avant** `fill()` (qui n'y touche jamais) ; `is_valid()` court-circuite dessus avant toute
validation, et `is_save_allowed()` double-garde. Le honeypot est vérifié sur les mêmes méthodes
que la CSRF (`csrf_required` : tout sauf GET et HEAD), dans `Request::form`. Pas de
contournement possible.

### 🟠 F4 — `readonly` / `disabled` jamais posés sur 9 champs sur 18
**Corrigé (2.2.0).** Les templates (devenus les composants `form.component.*` en 4.1) `base_datetime`, `base_file`, `base_special`, `base_string` et
`base_hidden` testent tous `readonly.choice` / `disabled.choice`, mais **9 des 18 implémentations
de `render()` ne les inséraient pas dans le contexte**. Tera 1 évaluant une variable absente à
faux, l'attribut n'était simplement jamais émis — sans erreur, sans trace, sans test rouge. La
fonctionnalité n'avait donc jamais fonctionné sur ces champs. `text.rs` portait même un
commentaire `// IMPORTANT: Inject readonly/disabled config` suivi de rien.

Le correctif ne complète pas les 9 rendus fautifs : il **collapse le contrat en un chemin unique**.
`FormField::base_context()` fournit `field`, `readonly` et `disabled`, et les 18 rendus en partent.
Un 19ᵉ type de champ hérite du contrat sans avoir à y penser — c'est ce qui empêche le 10ᵉ oubli.
Révélé par la migration Tera 2, qui transforme la variable absente en erreur de rendu.

### 🔴 F5 — Marquage des champs sensibles : conception non contournable
**Ajouté (2.2.0).** `FieldConfig::is_password` est **privé**, **à sens unique** et **dérivé du
type** :

* privé — aucun code externe ne peut le remettre à `false`, il n'y a plus de champ public ;
* `mark_password()` l'active, **aucune opération ne le désactive** — un champ déclaré sensible ne
  peut pas cesser de l'être en cours d'exécution ;
* `FieldConfig::new` le pose pour tout `type_field == "password"`, quel que soit le constructeur —
  la protection ne peut donc pas être perdue par **omission**, qui est le mode de défaillance le
  plus probable ;
* le lecteur `is_password()` reteste le type en second rideau, si bien qu'une désérialisation
  posant le drapeau à `false` reste sans effet.

Il remplace les comparaisons `field_type() == "password"` jusque-là éparpillées dans `fill()` :
un seul point d'interrogation pilote désormais le rendu du widget, le saut en GET, le relâchement
de `required` en édition, le masquage dans les journaux et la sérialisation vers `form_fields`.
Un champ portant un secret sans être de type password (clé d'API, jeton) hérite de tout cela via
`mark_password()`, ce qu'un test sur le type ne permettra jamais.

### 🟠 F6 — Échec CSRF totalement silencieux — ✅ CORRIGÉ (2026-09-22)
`force_invalid` (posé par `Request::form()` sur CSRF KO, cf. F3 ci-dessus)
court-circuite `is_valid()` **avant** que `HiddenField::validate()` ne puisse
poser son propre message d'erreur CSRF — lequel dépendait de
`set_expected_value()`, **jamais appelé en production** (code mort). Résultat :
un CSRF invalide/expiré échouait sans **aucun** message nulle part — l'utilisateur
voyait juste le formulaire revenir vide, sans explication. Corrigé dans
`Request::form()` (`http/request.rs`) : `t("csrf.invalid_or_missing")` est
poussé directement dans `Forms.errors` dès la détection, avant le court-circuit.
Détail complet : [../../flux/requete-csrf-upload.md](../../flux/requete-csrf-upload.md) (C6).

### 🟡 F7 — `Request::is_get/is_post/is_put/is_delete` supprimées — RUPTURE D'API (2026-09-22)
Ces 4 méthodes n'avaient plus qu'un seul usage réel dans tout le framework : le
check honeypot (`self.is_post()` → inliné en `self.method == Method::POST`).
Leur unique raison d'être historique était le boilerplate de validation
`if request.is_post() && form.is_valid() {...} else {...}`, remplacé par
l'ancien `ValidationForm::try_new()` (devenu `try_form` en 4.0, ci-dessus), qui dispatche lui-même sur la méthode
via `http::Method::is_safe()`. Supprimées avec les tests associés ; nouveaux
tests de régression honeypot ajoutés (`runique/tests/forms/test_validation_form.rs`) puisque ce
comportement n'était pas testé directement avant.
**Addendum (2026-09-24)** : 5 exemples de code dans `demo-app/seed.sql` (contenu du site de démo,
hors framework) utilisaient encore `request.is_post()` — trouvés et corrigés un mois après cette
suppression, lors d'un audit complet des exemples affichés sur le site (voir
[[project_derive_form_v1_removal]] addendum pour la leçon générale sur cette 3ᵉ surface manquée).

### 🟠 F8 — `allow_get` par défaut sur `is_submitted()` : footgun CSRF par défaut — ✅ CORRIGÉ (2026-09-22)
GET/HEAD sont les **seules** méthodes exemptées de CSRF (`csrf_required()`).
Le défaut initial de `allow_get` (`Forms::is_submitted()`, `true` dès que
les champs portent des données) signifiait que **tout** formulaire — y
compris login/inscription/contact, qui modifient l'état — auto-validait sur
GET dès que la query string correspondait aux noms de champs, et exécutait
donc son effet de bord (connexion, écriture DB, envoi d'email) **sans aucun
token CSRF**. Trouvé en migrant Campanile vers `ValidationForm` : chaque
formulaire mutant y aurait nécessité une surcharge manuelle
(`allow_get() -> false`) — répétée sur 4 formulaires côté app, en plus des
2 déjà nécessaires côté framework (`ForgotPasswordForm`/`PasswordResetForm`).
Le vrai défaut sûr doit vivre dans le framework, pas être délégué à chaque
auteur d'app. `allow_get` retombe maintenant sur **`false`**
inconditionnellement ; seul un formulaire de recherche/filtre GET (lecture
seule) doit opter explicitement pour `is_submitted()`. Aucun formulaire de demo-app ne le fait
aujourd'hui (le `UsernameForm` cité auparavant n'existe plus). Les surcharges désormais redondantes (`ForgotPasswordForm`,
`PasswordResetForm`, et les 4 formulaires Campanile) ont été retirées.

### 🟠 F9 — Type de colonne absent sur les vrais formulaires — ✅ CORRIGÉ (2026-11-03)
`column_type` n'était posé qu'à l'admin : un `#[form(schema = …)]` ne contrôlait pas sa valeur
contre sa colonne, et `cleaned` restait sur `T`. `enforce_limits` appelle maintenant
`apply_column_type`, **en dernier** : placé avant ses contrôles, il masquait les `max_length`
relâchés.

### 🟠 F10 — `add_js` sans SHA ni nonce — ✅ CORRIGÉ (2026-11-04)
`Forms::set_csp_nonce` n'était jamais appelée, et `js.html` passe par le filtre `static` : ni
nonce, ni `integrity`. `request.form` pose le nonce ; le filtre `static_integrity` lit le hash
du fichier calculé au démarrage. Voir [../context/extensions-et-middleware-config.md](../context/extensions-et-middleware-config.md).
