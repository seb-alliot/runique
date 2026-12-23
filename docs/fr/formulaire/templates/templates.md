# Rendu dans les templates

[← Erreurs de base de données](/docs/fr/formulaire/erreurs)

---

## Formulaire complet

```html
<form method="post">
  {% form.inscription_form %}
  <button type="submit">S'inscrire</button>
</form>
```

Rend automatiquement : tous les champs, les labels, les erreurs de validation, le token CSRF et les scripts JS.

Le HTML de chaque champ vient d'un composant Tera que le projet peut remplacer : voir [Composants de formulaire](/docs/fr/formulaire/component).

---

## Champ par champ

```html
<form method="post">
  <div class="row">
    <div class="col-6">{% form.inscription_form.username %}</div>
    <div class="col-6">{% form.inscription_form.email %}</div>
  </div>
  {% form.inscription_form.password %}
  <button type="submit">S'inscrire</button>
</form>
```

---

Le **premier champ déclaré** du formulaire emporte avec lui les champs cachés (jeton CSRF et nom du formulaire), où qu'il soit placé dans le template. Rendez-les tous, ou au moins ce premier champ : sans lui, l'envoi est refusé (CSRF) ou ignoré (nom absent).

---

## Erreurs globales

```html
{% if inscription_form.form_errors %}
<div class="alert alert-danger">
  {% for msg in inscription_form.form_errors %}
  <p>{{ msg }}</p>
  {% endfor %}
</div>
{% endif %}
```

> `form_errors` → `Vec<String>`, les erreurs non liées à un champ (ex: "Identifiants invalides").
> `errors` → map `{ field_name: message }`, les erreurs par champ plus les erreurs globales sous la clé `global`.

En rendu champ par champ, vous pouvez aussi appeler le composant de Runique. Il affiche les erreurs globales et charge `css/forms.css`, la feuille de style des erreurs :

```html
{% if inscription_form.errors %}
{{ <form.component.errors errors={inscription_form.form_errors}/> }}
{% endif %}
```

---

## Données de champ en JSON

Les formulaires sérialisent automatiquement `errors`, `form_errors`, `html`, `rendered_fields`, `fields`, `js_files`, `rendered_js` (le bloc `<script>` déjà rendu, avec le nonce CSP) et `honeypot_html` (le champ piège de l'anti-bot, vide sans lui).

Dans `fields`, la clé `component` d'un champ donne le nom du composant qui le rend (`form.component.text`).

---

← [**Erreurs de base de données**](/docs/fr/formulaire/erreurs) | [**Composants de formulaire**](/docs/fr/formulaire/component) →
