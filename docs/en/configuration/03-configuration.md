# Configuration

All configuration is handled through `.env` and loaded into a `RuniqueConfig` struct.

## Table of Contents

| Module | Description |
| --- | --- |
| [The .env file](/docs/en/configuration/variables) | Complete examples (dev, production), secret key |
| [Access in Code](/docs/en/configuration/code) | `RuniqueConfig`, validation, conditional configuration |
| [Builder](/docs/en/configuration/builder) | Classic Builder, Intelligent Builder, methods, default values |
| [Passwords](/docs/en/configuration/password) | `PasswordConfig`: Auto, Manual, Delegated, Custom, `password_init()`, `hash()`, `verify()` |
| [Internationalisation (i18n)](/docs/en/configuration/i18n) | Languages, `.with_lang()`, `t()`, `tf()`, `LANG` variable, `locales/` folder, fallback |
| [Structured Tracing](/docs/en/configuration/tracing) | `RuniqueLog`, per-domain activation, `.dev()`, `runique_log!` |
| [External process](/docs/en/configuration/subprocess) | `with_subprocess`: a prefix forwarded to a Node, Bun or Deno process that Runique starts and supervises |

## Next Steps

← [**Architecture**](/docs/en/architecture) | [**Routing**](/docs/en/routing) →

