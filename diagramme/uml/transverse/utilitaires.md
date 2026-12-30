# UML — Modules transverses (errors, flash, mailer, password, i18n)

Modules utilitaires sans flux de données propre, regroupés ici pour la complétude.

## errors — `RuniqueError` / `ErrorContext`

[`errors/types/runique_error.rs`](../../../runique/src/errors/types/runique_error.rs) ·
[`errors/debug/error_context.rs`](../../../runique/src/errors/debug/error_context.rs)

```mermaid
classDiagram
    class ErrorContext {
        +StatusCode status_code
        +ErrorType error_type
        +String timestamp / title / message
        +Option~String~ debug_repr / details
        +Option~TemplateInfo~ template_info
        +Option~RequestSnapshot~ request_info
        +Vec~StackFrame~ stack_trace
        +EnvironmentInfo environment
    }
    class ErrorType {
        <<enum>> Template / NotFound / Internal / Database / Validation / BadRequest
    }
    class RuniqueError {
        <<enum>>
        Build(BuildError) / Internal / Forbidden / NotFound
        Validation(String) / Database(String) / Io(String)
        Template « message, Option~usize~ line, Option~String~ template »
        Custom « message, Option~Arc~ source »
        +template(&tera::Error) Self
        +status() StatusCode / error_type() ErrorType
    }
    class StackFrame {
        +usize level
        +String message
        +Option~String~ debug_repr / location
    }
    class TemplateInfo { +String name +Option source +Option line_number +Vec available_templates }
    class RequestSnapshot { +String method +String path +Option query +StrMap headers }
    class EnvironmentInfo { +debug_mode +rust_version « build.rs » +runique_version }
    ErrorContext *-- ErrorType
    ErrorContext *-- "*" StackFrame
    ErrorContext *-- "0..1" TemplateInfo
    ErrorContext *-- "0..1" RequestSnapshot
    ErrorContext *-- EnvironmentInfo
```

`RuniqueError::Template` lit sa ligne dans le span de l'erreur Tera (`tera_error_line`),
plus par regex sur le texte. `rust_version` est relevé à la compilation (`build.rs`), pas
par `rustc --version` à l'exécution. La version de l'application vient de
`app_package(base_dir)` (`errors/debug/page_source.rs` : lecture du `Cargo.toml` du projet, page de
debug seulement) et
arrive dans le contexte (`app_name`, `app_version`).

`debug_repr`/`stack_trace`/`request_info` ne sont rendus qu'avec `config.debug`
(`middleware/errors/error_pages.rs` : `debug_error.html` en debug, `status.html` sinon).

## flash — messages éphémères

[`flash/message.rs`](../../../runique/src/flash/message.rs) (`FlashMessage`, `MessageLevel`),
[`flash/extractor.rs`](../../../runique/src/flash/extractor.rs) (`Message`)

```mermaid
classDiagram
    class Message {
        +Session session
        -push(FlashMessage) [async, insert tracé]
        +success/error/info/warning(msg) [async]
        +get_all() Messages [async, read+remove]
    }
    class FlashMessage {
        +String content
        +MessageLevel level
        +new / success / error / info / warning
    }
    class MessageLevel {
        <<enum>> Success / Error / Info / Warning
        +as_css_class() &str
    }
    Message ..> FlashMessage
    FlashMessage *-- MessageLevel
```

Écritures session **tracées** (`.trace`) ; lectures = défaut vide bénin. Audit clean.

## mailer — `Email` / `MailerConfig`

[`mailer/mod.rs`](../../../runique/src/mailer/mod.rs)

```mermaid
classDiagram
    class MailerConfig {
        +MailerBackend backend
        +String from
        +from_env() Option~Self~
    }
    class SmtpConfig {
        +String host / username / password
        +u16 port
        +bool starttls
    }
    class Email {
        -String to / subject
        -Option~String~ html / text / reply_to
        +new() / to / subject / reply_to
        +template(…) Result
        +html(body) / text(body)
        +send() async Result
    }
    class MailerBackend { <<enum>> Smtp(SmtpConfig) / Console }
    MailerBackend ..> SmtpConfig
    MailerConfig *-- MailerBackend
    Email ..> MailerConfig : MAILER_CONFIG global
```

Fonctions : `mailer_init(config)`, `mailer_init_from_env()`, `mailer_configured()`,
`dispatch_email(to, subject, body)`. `MAILER_CONFIG` est un `OnceLock`.

## password — hash (argon2/bcrypt/scrypt)

[`security/password/`](../../../runique/src/security/password/)

```mermaid
classDiagram
    class PasswordService {
        +new(config)
        +hash(password) Result~String~
        +verify(password, hash) bool
        +auto_process(field) / check_typed(password)
        +is_algorithm_current(hash) / is_already_hashed(value)
    }
    class BaseHash {
        +hash(password, algorithm: &Manual) Result
        +verify(password, hash) bool
        +detect_algorithm(hash)
    }
    class Manual {
        <<enum>>
        Argon2 / Bcrypt / Scrypt
        Custom(Box~dyn PasswordHasher~)
    }
    class PasswordConfig {
        <<enum>>
        Delegated(External)
        Auto(AutoConfig)
        Manual(Manual)
        Custom(Box~dyn PasswordHandler~)
        +auto() / auto_with(algo) / manual(algo) / custom(handler)
    }
    PasswordService --> PasswordConfig
    BaseHash ..> Manual
    note for PasswordService "dummy_hash / sign_in_dummy_hash pour timing-constant (anti user-enumeration)"
```

Configuration globale : `password_init(config)` (`OnceLock`, le premier appel gagne,
`build()` l'appelle avec `config.password`) puis `password_get()` partout — la
réinitialisation intégrée comprise. Le hachage automatique (`Auto`) ne touche qu'une
valeur venue de la requête : elle est hachée même si elle a la forme d'un hash ; seule
une valeur posée par le code peut en être un. À la vérification, un hash demandant un
coût au-delà des plafonds est refusé avant tout calcul : argon2 `m ≤ 64 Mio, t ≤ 8,
p ≤ 4`, scrypt `log_n ≤ 17, r ≤ 8, p ≤ 4`, bcrypt `cost ≤ 14`.

## i18n — `Lang`

[`runique_i18n/src/language/`](../../../runique/runique_i18n/src/language/)

```mermaid
classDiagram
    class Lang {
        <<enum 9 langues : Fr En It Es De Pt Ja Zh Ru>>
        +code() &str
        +from_env / find / from_dotenv / from_accept_language / available
    }
    note for Lang "fonctions : current_lang / set_lang / set_default_lang, t(key) / tf(key, args)"
```

## Anomalies / flux suspects

### ✅ TR1 — Exposition des détails d'erreur : faux positif
`ErrorContext` porte `debug_repr`, `stack_trace`, `request_info` (headers inclus), mais le rendu
détaillé dépend de `config.debug` (`middleware/errors/error_pages.rs`). Classé « Faux positif » dans
[../../anomalies.md](../../anomalies.md).

### 🟡 TR2 — `MailerConfig.password` en clair dans les logs — ✅ CORRIGÉ
**Corrigé (2.1.21).** `MailerConfig` dérivait `Debug` → `{:?}` imprimait le mot de passe SMTP en
clair. Impl `Debug` manuelle masquant `password: "***"`. (Le secret reste en `String` en mémoire,
inévitable pour l'auth SMTP, mais n'est plus exposable via un log.)
