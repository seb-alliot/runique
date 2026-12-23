# Composants de formulaire

[← Rendu dans les templates](/docs/fr/formulaire/templates)

---

Chaque champ de formulaire est rendu par un composant Tera, `form.component.*`. Un projet en remplace un avec `.with_component(clé, contenu)`, dans le builder. Les tags `{% form.x %}`, `{% form.x.champ %}` et `{% form.x.js %}` ne changent pas : ils affichent le composant du projet dès qu'il est donné.

---

## Liste des composants

La clé est une variante de `component::form::Field` ; `component` est dans le prelude.

| Clé | Composant | Rend |
| --- | --- | --- |
| `Field::Text` | `form.component.text` | texte, email, mot de passe, URL, téléphone, zone de texte, texte enrichi |
| `Field::Number` | `form.component.number` | entier, flottant, décimal, pourcentage, curseur |
| `Field::Boolean` | `form.component.boolean` | une case seule, ou un bouton radio seul |
| `Field::Checkbox` | `form.component.checkbox` | un groupe de cases |
| `Field::Radio` | `form.component.radio` | un groupe de boutons radio |
| `Field::Select` | `form.component.select` | une liste, à un ou plusieurs choix |
| `Field::Datetime` | `form.component.datetime` | date, heure, date et heure, durée |
| `Field::File` | `form.component.file` | fichier, média, binaire |
| `Field::Color` | `form.component.color` | couleur |
| `Field::Special` | `form.component.special` | slug, UUID, JSON, adresse IP |
| `Field::Errors` | `form.component.errors` | les erreurs du formulaire lui-même, au-dessus des champs |

Remplacer `Field::Text` change donc aussi les emails, les mots de passe et les zones de texte.

Le champ caché, le champ piège de l'anti-bot et le nom du formulaire (`form.internal.hidden`, `form.internal.honeypot`, `form.internal.form_name`) portent la sécurité du formulaire : ils n'ont pas de clé et ne se remplacent pas.

La page `/formulaires/composants` de demo-app affiche tous les champs avec les composants par défaut.

---

## Remplacer un composant

Écrivez le composant dans un fichier **hors du dossier des templates** (`TEMPLATES_DIR`), par exemple `components/form/text.html` à la racine du projet. Dans le dossier des templates, il serait chargé une seconde fois et Tera refuserait la double définition.

```html
{% component form.component.text(
    field: map,
    form: map,
    readonly: map,
    disabled: map,
    input_type: string,
    min_length: integer = none,
    max_length: integer = none,
    rows: integer = 10,
) %}
<div class="champ{% if field.error %} champ-invalide{% endif %}">
    {% if field.label %}
    <label for="id_{{ form.name }}-{{ field.name }}">
        {{ field.label }}{% if field.is_required.choice %} <span aria-hidden="true">*</span>{% endif %}
    </label>
    {% endif %}

    {% if input_type == "textarea" or input_type == "richtext" %}
    <textarea
        id="id_{{ form.name }}-{{ field.name }}"
        name="{{ field.name }}"
        rows="{{ rows }}"
        placeholder="{{ field.placeholder }}"
        {% if input_type == "richtext" %}class="richtext-editor"{% endif %}
        {% if min_length is not none %}minlength="{{ min_length }}"{% endif %}
        {% if max_length is not none %}maxlength="{{ max_length }}"{% endif %}
        {% if field.is_required.choice %}required{% endif %}
        {% if readonly.choice %}readonly{% endif %}
        {% if disabled.choice %}disabled{% endif %}
        {% for key, value in field.html_attributes %}{{ key }}="{{ value }}" {% endfor %}
    >{{ field.value }}</textarea>
    {% else %}
    <input
        type="{{ input_type }}"
        id="id_{{ form.name }}-{{ field.name }}"
        name="{{ field.name }}"
        value="{{ field.value }}"
        placeholder="{{ field.placeholder }}"
        {% if min_length is not none %}minlength="{{ min_length }}"{% endif %}
        {% if max_length is not none %}maxlength="{{ max_length }}"{% endif %}
        {% if field.is_required.choice %}required{% endif %}
        {% if readonly.choice %}readonly{% endif %}
        {% if disabled.choice %}disabled{% endif %}
        {% for key, value in field.html_attributes %}{{ key }}="{{ value }}" {% endfor %}
    >
    {% endif %}

    {% if field.error %}
    <p class="champ-erreur">{{ field.error }}</p>
    {% endif %}
</div>
{% endcomponent form.component.text %}
```

Donnez-le au builder, dans `src/main.rs` :

```rust
use runique::prelude::*;

let app = RuniqueApp::builder(config)
    .with_component(
        component::form::Field::Text,
        include_str!("../components/form/text.html"),
    )
    .routes(url::routes())
    .build()
    .await?;
```

`.with_component(…)` s'appelle une fois par composant à remplacer. Le contenu est compilé avec le projet : une modification demande une recompilation. `{% static %}`, `{% runique_static %}` et `{% link %}` y fonctionnent comme dans un template, et les valeurs sont échappées.

Un composant ne voit que ses paramètres : il n'a pas accès aux variables de la page. N'y écrivez pas `{% csrf %}` : le premier champ du formulaire apporte déjà le jeton, et le démarrage serait refusé.

---

## Paramètres

Un paramètre avec une valeur par défaut n'est pas toujours passé par Runique. Votre signature doit lui en donner une aussi. Pour ignorer des paramètres, terminez la signature par `...rest` :

```html
{% component form.component.select(field: map, form: map, choices: array, ...rest) %}
```

### Communs à tous les champs

Tous les composants, sauf `errors`, reçoivent ces quatre paramètres :

| Paramètre | Contenu |
| --- | --- |
| `field: map` | la configuration du champ (tableau suivant) |
| `form: map` | `form.name`, le nom du formulaire, qui rend l'`id` unique dans la page |
| `readonly: map` | `readonly.choice` (booléen) et `readonly.message` |
| `disabled: map` | `disabled.choice` (booléen) et `disabled.message` |

| Clé de `field` | Contenu |
| --- | --- |
| `name`, `label`, `placeholder` | textes du champ |
| `value` | valeur courante ; toujours vide pour un mot de passe |
| `error` | message d'erreur, absent sans erreur |
| `is_required` | `choice` et `message` |
| `type_field` | type du champ (`text`, `number`, `date`, `select-multiple`…) |
| `html_attributes` | attributs posés par `.attr(…)`, à écrire dans une boucle |

### Propres à chaque composant

| Composant | Paramètres |
| --- | --- |
| `text` | `input_type: string`, `min_length: integer = none`, `max_length: integer = none`, `rows: integer = 10` |
| `number` | `config: map`, `field_hint: string = none` |
| `boolean` | `input_type: string`, `checked: bool`, `checked_value: string` |
| `checkbox`, `radio` | `choices: array`, `meta: map` |
| `select` | `choices: array`, `multiple: bool` |
| `datetime` | `min_date`, `max_date`, `min_time`, `max_time`, `min_datetime`, `max_datetime` (`string = none`), `min_seconds`, `max_seconds` (`integer = none`), `field_hint: string = none` |
| `file` | `is_file: bool`, `is_image: bool = false`, `multiple: bool = false`, `allowed_extensions: map = none`, `max_size: integer = none`, `max_size_mb: float = none`, `max_files: integer = none`, `max_width: integer = none`, `max_height: integer = none`, `extensions_hint`, `max_size_hint`, `max_files_hint`, `dimensions_hint` (`string = none`) |
| `color` | `@csp_nonce: string = none` |
| `special` | `field_hint: string`, `rows: integer = 10` |
| `errors` | `errors: array` (seul paramètre) |

- Chaque élément de `choices` a `value`, `label` et `selected`.
- `config` a une seule clé, le type du nombre : `Integer` (`min`, `max`), `Float`, `Decimal` et `Percent` (`value.min`, `value.max`), `Range` (`value.min`, `value.max`, `default`, `step`). Une borne non déclarée vaut `none` : testez-la avec `is not none`, car `{% if … %}` écarterait aussi une borne à 0.
- Les paramètres `*_hint` sont des aides déjà traduites dans la langue du visiteur.
- `csp_nonce` est le nonce de la requête, à poser sur un `<script>` écrit par le composant.

### Lecture seule

HTML ignore `readonly` sur les cases, les radios, les listes, les fichiers, les curseurs et le sélecteur de couleur. Un composant qui remplace l'un d'eux écrit donc `disabled` dans les deux cas :

```html
{% if readonly.choice or disabled.choice %}disabled{% endif %}
```

Côté serveur, un champ verrouillé n'est jamais lu depuis la requête, quel que soit le HTML affiché.

---

## Contrôles au démarrage

`build()` vérifie les composants, en développement comme en production. Une erreur arrête le démarrage avec un message, écrit dans la langue de l'application, qui nomme le composant.

| Cause | Correction |
| --- | --- |
| deux `.with_component(…)` pour la même clé | n'en garder qu'un |
| le contenu ne définit pas le composant de la clé | nommer le composant `form.component.text` pour `Field::Text`, etc. |
| la signature ne déclare pas un paramètre passé par Runique | le déclarer, ou finir par `...rest` |
| la signature exige un paramètre que Runique ne passe pas toujours | lui donner une valeur par défaut |
| un paramètre est déclaré avec un autre type | reprendre le type des tableaux ci-dessus |
| le corps lit une variable que la signature ne déclare pas | la déclarer ; le message propose le nom voisin s'il ressemble à une faute de frappe |
| le corps écrit `{% csrf %}` | le retirer |
| un fichier du projet porte un ancien nom, comme `base_string.html` | voir ci-dessous |

---

## Migrer depuis `base_*.html`

Avant la 4.1, un fichier `base_string.html` placé dans les templates du projet remplaçait celui de Runique. À la racine du dossier des templates, un tel fichier refuse maintenant le démarrage ; dans un sous-dossier, c'est un template ordinaire.

| Ancien fichier | Clé |
| --- | --- |
| `base_string.html` | `Field::Text` |
| `base_number.html` | `Field::Number` |
| `base_boolean.html` | `Field::Boolean` |
| `base_checkbox.html` | `Field::Checkbox` |
| `base_radio.html` | `Field::Radio` |
| `base_select.html` | `Field::Select` |
| `base_datetime.html` | `Field::Datetime` |
| `base_file.html` | `Field::File` |
| `base_color.html` | `Field::Color` |
| `base_special.html` | `Field::Special` |
| `form_errors.html` | `Field::Errors` |
| `base_hidden.html`, `base_honeypot.html`, `base_form_name.html` | aucune : renommer ou supprimer le fichier |

1. Déplacez le fichier hors du dossier des templates.
2. Entourez son contenu de `{% component … %}` et `{% endcomponent … %}`, avec les paramètres du composant.
3. Donnez-le à `.with_component(…)`.
4. Remplacez les `{% include "base_string.html" %}` restants par `{% form.x.champ %}`.

En Rust, `FieldConfig::new` prend une clé à la place d'un nom de template :

```rust
// Avant
FieldConfig::new("titre", "text", "base_string.html");

// Après
FieldConfig::new("titre", "text", component::form::Field::Text);
```

`FieldConfig::template_name` est retiré et `FormField::template_name()` devient `component_name()`, qui rend le nom du composant (`form.component.text`). Dans le JSON d'un formulaire, la clé `template_name` d'un champ devient `component`.

---

← [**Rendu dans les templates**](/docs/fr/formulaire/templates) | [**Exemple complet**](/docs/fr/formulaire/exemple) →
