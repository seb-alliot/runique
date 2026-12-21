# Configuration

Toute la configuration est facilitée via `.env` et est chargée dans une struct `RuniqueConfig`.

## Table des matières

| Module | Description |
| --- | --- |
| [Fichier .env](/docs/fr/configuration/variables) | Exemples complets (dev, production), clé secrète |
| [Accès dans le code](/docs/fr/configuration/code) | `RuniqueConfig`, validation, config conditionnelle |
| [Builder](/docs/fr/configuration/builder) | Builder classique, Builder Intelligent, méthodes, valeurs par défaut |
| [Mots de passe](/docs/fr/configuration/password) | `PasswordConfig` : Auto, Manual, Delegated, Custom, `password_init()`, `hash()`, `verify()` |
| [Internationalisation (i18n)](/docs/fr/configuration/i18n) | Langues, `.with_lang()`, `t()`, `tf()`, variable `LANG`, dossier `locales/`, repli |
| [Tracing structuré](/docs/fr/configuration/tracing) | `RuniqueLog`, activation par domaine, `.dev()`, `runique_log!` |
| [Processus externe](/docs/fr/configuration/subprocess) | `with_subprocess` : préfixe relayé à un processus Node, Bun ou Deno lancé et surveillé par Runique |

## Prochaines étapes

← [**Architecture**](/docs/fr/architecture) | [**Routing**](/docs/fr/routing) →
