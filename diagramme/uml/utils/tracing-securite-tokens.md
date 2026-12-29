# UML — utils : tracing, TraceResult, tokens CSRF/CSP

## Tracing — `RuniqueLog` (arbre par domaine)

[`log/`](../../../runique/src/log/)

```mermaid
classDiagram
    class RuniqueLog {
        -Option~String~ subscriber_level
        +Option~FormTracing~ forms
        +Option~MiddlewareTracing~ middleware
        +Option~SessionTracing~ session
        +Option~AuthTracing~ auth
        +Option~AdminTracing~ admin
        +Option~DbTracing~ db
        +Option~MailerTracing~ mailer
        +Option~MigrationTracing~ migration
        +Option~TemplatesTracing~ templates
        +Option~ErrorsTracing~ errors
        +Option~BuilderTracing~ builder
        -Vec~LogOutput~ outputs
        -bool external / manual
        +new() / subscriber_level / output / external / manual / dev
        +forms / middleware / … / builder (closures par domaine)
        +with_env_levels()
        +init_subscriber() Vec~WorkerGuard~
    }
    class LogOutput {
        <<enum>> Stdout / File(path, rotation) / Custom(Arc~dyn LogSink~)
    }
    class LogRotation { <<enum>> Daily (défaut) / Hourly / Never }
    class LogSink { <<trait>> +log(&LogRecord) }
    class LogRecord { +Level level +&str target +file / line +String message +fields }
    RuniqueLog *-- "*" LogOutput
    LogOutput *-- LogRotation
    LogOutput ..> LogSink
    LogSink ..> LogRecord
```

Chaque `*Tracing` (FormTracing, AuthTracing, AdminTracing…) = sous-struct avec une feuille
`Option<LogLevel>` par sous-canal (`LogLevel` = `tracing::Level` du prelude) → activation fine par domaine. `get_log().<domaine>.<canal>` lit le niveau réglé.

## Messages — `log/themes/`

Runique n'écrit ses propres lignes que par les fonctions de
[`log/themes/`](../../../runique/src/log/themes/), un fichier par thème. La macro `messages!`
([`log/messages.rs`](../../../runique/src/log/messages.rs)) les déclare :

```rust
fn list(%resource, page, rows) [admin.list] => keys::admin::log::LIST;
```

Entre parenthèses, les champs de la ligne ; entre crochets, le canal qui donne le niveau, ou un
niveau fixe ; à droite, la clé de traduction du message. La cible est `runique::log::<thème>`.
Chaque fonction est `#[track_caller]` : le champ `at` donne le fichier et la ligne de l'appelant, et
`LogRecord` les reprend. `runique_log!(level, …)` reste la macro des projets.

## TraceResult — ne pas avaler les `Result`

[`log/trace_ext.rs`](../../../runique/src/log/trace_ext.rs)

```mermaid
classDiagram
    class TraceResult~T~ {
        <<trait>>
        +trace(level: Option~Level~, ctx) Option~T~
        +trace_or(level: Option~Level~, default: Level, ctx) Option~T~
        +variante renvoyant T::default()
    }
    note for TraceResult "trace_or = jamais muet : niveau default si la catégorie est désactivée\n(sites sécurité-critiques : fixation de session, login exclusif, email reset…)"
```

Outil public, pour les projets : Runique passe par ses messages de thème. `result.trace(level, "ctx")`
logge `file:line` + l'erreur puis renvoie `Option`, au lieu d'un `.ok()` muet. `ctx` est une clé
de traduction `log.*`, résolue seulement quand une erreur est loggée.

## Tokens — CSRF & CSP nonce

[`security/`](../../../runique/src/security/)

```mermaid
classDiagram
    class CsrfToken {
        +String 0
        +generate_with_context(ctx, secret)$
        +masked() / unmasked(masked)$ / as_str()
    }
    class CsrfContext { <<enum>> Anonymous(session_id) / Authenticated(user_id) }
    class CspNonce { -String +generate()$ +as_str() +base64_encode(data)$ }
    class SessionKey {
        -[u8; 32]
        +derive(secret)$
        +seal(plain, bound_to)
        +open(sealed, bound_to)
    }
    CsrfToken ..> CsrfContext : generate_with_context()
```

`CsrfToken` ([`security/csrf/token.rs`](../../../runique/src/security/csrf/token.rs)) : généré par
HMAC-SHA256 (secret, étiquette de domaine, option, 32 octets aléatoires), masqué en base64
(`mask_csrf_token` / `unmask_csrf_token`, anti BREACH) ; lié au contexte (anonyme vs
authentifié) pour invalider le token à l'élévation de privilège. Le jeton est gardé en session
et comparé en temps constant. `CspNonce` : nonce par
requête injecté dans la CSP + les `<script nonce>`. `SessionKey` : chiffrement de `session_data`,
clé jamais affichée par `Debug` (voir [../middleware/sessions.md](../middleware/sessions.md)).

## Reste utils (data/flux, pas de classe notable)

- La CLI vit dans la crate [`runique_cli/`](../../../runique/runique_cli/src/) (`master`,
  `migration`, `create_superuser`, `new_project`, `test_runner`, `table_runique`), plus dans
  `runique/src/cli/`.
- `auth/reset_token/entity` : Model `eihwaz_reset_tokens` (cf. [merise](../../merise/modele-donnees.md) + [auth](../auth/authentification.md)).
- `aliases/` (`types`, `constructors`) : alias de types. `utils/` : la clé et les champs d'une ligne
  (`by_field_name`, `row_key`, `with_primary_key`). Pas de modèle de données propre.
- `config/env` : `is_dev()` (`RUNIQUE_ENV=dev`, `dev_from`, `runique_env_is_known`) et
  `is_debug()` (`DEBUG`, pages d'erreur seules), lus une fois après le `.env`
  (`read_after_dotenv`) ; `css_token()` (`config/asset_token`) = jeton `?v=` des statiques, calculé sur les
  fichiers du projet **et** ceux de Runique (un SRI nouveau sur une URL inchangée bloquait
  l'ancien fichier gardé en cache).
- `private_file::write(path, bytes)` (crate `runique_atomic`, réexporté par `runique::atomic`) : fichier
  secret en `0600` (Unix), qu'il soit nouveau ou déjà là — `.env` de `runique new`, `key.pem` d'ACME.

## Anomalies / flux suspects

### 🟢 Tracing infra = audit clean
Une erreur ignorée passe par un message de thème (`.inspect_err(…).ok()`). Aux endroits critiques,
le niveau de repli (`[canal or WARN]`) l'écrit même quand le canal est coupé. Rien à corriger ici.
