# Formulaires

## Sommaire

- [Vue d'ensemble](#vue-d-ensemble)
- [Extraction de formulaire : `request.form("nom")`](/docs/fr/formulaire/prisme)
- [Trait RuniqueForm](/docs/fr/formulaire/trait)
  - Structure de base
  - Méthodes du trait
  - Pipeline `is_valid()`
- [Helpers de conversion typée](/docs/fr/formulaire/helpers)
  - Colonnes posées par le code : `add_value`
  - Accéder aux champs : `fields`, `field_mut`, `fields_mut`
- [Types de champs](/docs/fr/formulaire/champs)
  - TextField, NumericField, BooleanField, ChoiceField, RadioField…
  - Récapitulatif
- [Erreurs de base de données](/docs/fr/formulaire/erreurs)
- [Rendu dans les templates](/docs/fr/formulaire/templates)
- [Composants de formulaire](/docs/fr/formulaire/component)
  - Liste, paramètres et remplacement
  - Contrôles au démarrage
  - Migration depuis `base_*.html`
- [Exemple complet & pièges courants](/docs/fr/formulaire/exemple)

---

<a id="vue-densemble"></a>

## Vue d'ensemble

Runique fournit un système de formulaires puissant, inspiré de Django. Il existe **deux approches** :

1. **Manuelle** : définir les champs via le trait `RuniqueForm`.
2. **Automatique** : dériver un formulaire depuis un schéma `model!` avec `#[form(...)]`.

Les formulaires sont construits depuis la requête par `request.form("nom")`, qui les nomme et ne remplit (et ne contrôle le CSRF) que celui que la requête renvoie. `ValidationForm::try_form` le valide s'il a été envoyé (formats via le crate `validator`, hachage des mots de passe selon la `PasswordConfig`) ; un formulaire d'entité validé s'écrit ensuite avec `save` / `delete`.

---

## Prochaines étapes

← [**Routing**](/docs/fr/routing) | [**Templates**](/docs/fr/template) →
