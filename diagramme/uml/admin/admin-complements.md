# UML — Admin 4.0 : config, templates, middleware, history, forms internes

Complément de [admin-resource-permissions.md](admin-resource-permissions.md).

## AdminConfig

[`admin/config/settings.rs`](../../../runique/src/admin/config/settings.rs)

```mermaid
classDiagram
    class AdminConfig {
        +String prefix
        +bool enabled
        +String site_title
        +Option~String~ view_site_url
        +AdminTemplate templates
        +u64 page_size
        +u64 filter_size
        +usize search_max_len
        +Option~ResetLinkConfig~ reset_link
        +Option reset_password_email_template
        +Vec~String~ resource_order
        +Option~Arc~RateLimiter~~ rate_limiter
        +Option~Arc~LoginGuard~~ login_guard
        +view_site_href() &str
    }
    class AdminStaging {
        +AdminConfig config
        +bool enabled
        +bool robots_txt
        +Option~String~ sitemap_url
        ~Vec~DeclaredAdminRoute~ declared_routes
        ~Vec~String~ public_route_paths
        ~String mount_prefix
        ~AdminSite site
        +path() ≠ prefix()
        +site(f) / templates(f)
        +with_rate_limiter / with_login_guard
        +page_size / filter_size / search_max_len
        +site_title / resource_order / view_site_url
        +sitemap / no_robots_txt / enable / disable
        ~public_prefix() String
    }
    class AdminSite {
        +register(ModelAdmin)
        +accounts_users(ModelAdmin)
    }
    AdminStaging *-- AdminConfig
    AdminStaging *-- AdminSite
```

Les modèles s'enregistrent sur `AdminSite`, via `.site(|s| s.register(…))`.

Deux segments indépendants : `path()` = où vit l'admin (`/admin`) ;
`prefix()` = ce qu'on met devant (`/secret` → `/secret/admin`). Ils ne
s'écrasent jamais, quel que soit l'ordre d'appel.

## Templates & stylesheets

[`admin/template/`](../../../runique/src/admin/template/)

```mermaid
classDiagram
    class PathAdminTemplate {
        +Option~String~ dev
        +&str runique
        +resolve() &str
    }
    class AdminTemplate {
        +PathAdminTemplate dashboard/login/list/create/edit/detail
        +PathAdminTemplate htmx / history / history_diff
        +ModelBlocks blocks
        +Overrides~GlobalBlock~ global_blocks
        +HashMap~Page,String~ page_stylesheets
        +with_dashboard / with_list / … / with_history_diff
        +block / block_stylesheet
        +global_block / global_block_stylesheet
        +page_stylesheet
        ~page_template(page) Option
        ~page_for(page, model) &str
    }
    class ModelTemplates {
        ~ModelBlocks blocks
        ~HashMap~Page,String~ pages
        ~HashMap~Page,String~ page_stylesheets
        +block / block_stylesheet
        +page / page_stylesheet
    }
    class Overrides~K~ {
        -HashMap~K,String~ html
        -HashMap~K,String~ stylesheet
        +block(k, path) / block_stylesheet(k, path)
    }
    class BlockTemplate {
        +PathAdminTemplate html
        +Option~Stylesheet~ stylesheet
    }
    class Stylesheet {
        <<enum>>
        Runique(&str)
        Dev(String)
    }
    class Page {
        <<enum>>
        Login Dashboard List Create Edit Detail
        History HistoryDiff Rights Transfer
        ~per_model() bool  « List Create Edit Detail »
    }
    class Block {
        <<enum>> blocs d'une page modèle
    }
    class GlobalBlock {
        <<enum>> layout + pages sans modèle
    }
    class PageSheets {
        ~build(templates, models, statics)
        ~without_integrity()  « dev »
        ~of(page, resource) &[ServedStylesheet]
    }
    AdminTemplate *-- "*" PathAdminTemplate
    AdminTemplate *-- Overrides
    ModelTemplates *-- Overrides
    Overrides ..> BlockTemplate : resolve
    BlockTemplate *-- Stylesheet
    ModelAdmin --> ModelTemplates
    AdminState --> PageSheets
```

Priorité, pour une page comme pour un bloc : **modèle > global > Runique**
(`page_for`, `Block::resolve`). Une page ne se remplace par modèle que si
`Page::per_model()` (List, Create, Edit, Detail) ; sinon refus au boot.
`ModelBlocks` est l'alias de `Overrides<Block>`.
Les feuilles de style sont résolues et hashées **au boot** (`PageSheets`), sans
`integrity` en développement (`without_integrity`), servies par page + ressource
courante via `chrome()`.

### Contrôles des surcharges au boot

Toujours actifs quand l'admin est activé, **quel que soit `RUNIQUE_ENV` ou `DEBUG`**
([`app/builder/templates.rs`](../../../runique/src/app/builder/templates.rs),
[`assemble.rs`](../../../runique/src/admin/template/assemble.rs)) :

```mermaid
sequenceDiagram
    participant B as build()
    participant A as assemble
    participant T as TemplateLoader
    participant P as Tera vierge

    Note over B: write_admin_blocks
    B->>A: check_replaced_views(models, routes Detail déclarées)
    Note over A: une vue remplacée par template ET par route → refus
    B->>A: dispatch(templates, models) → config.block_dispatch
    Note over A: page globale-seulement remplacée par modèle → refus
    Note over B: load_templates
    B->>T: init_with_integrity (blocs écrits en include modèle > global > Runique)
    Note over B: check_admin_pages
    B->>A: missing_pages(templates, models, loaded)
    Note over A: page surchargée (htmx compris) absente de Tera → refus, page + chemin nommés
    B->>T: load_without_replacements (config clonée, block_dispatch vidé)
    T-->>P: pages Runique d'origine
    B->>A: unknown_variables(pristine, loaded, templates, models)
    Note over A: variable lue par une surcharge ∉ clés fournies par la page → refus + clé la plus proche (Levenshtein ≤ 2)
```

Clés permises pour une page : celles que lit la page Runique d'origine
(`get_template_variables` sur le Tera vierge), plus `provided_unread(page)` —
clés de requête (`REQUEST_KEYS`), sections de traduction `admin_<section>_*`,
`page` (List), `resource_key` (Create/Edit/Rights) — plus `__tera_context`.
Tera refuse déjà lui-même, au chargement, un filtre / test / fonction / composant
inconnu ou un `include` absent ; une variable, il ne la refuse qu'au rendu : d'où ce contrôle.

### Contexte des pages (contrat des templates)

[`admin/router/context.rs`](../../../runique/src/admin/router/context.rs)

```mermaid
classDiagram
    class ListContext {
        +resource / resource_links / current_page
        +Vec~ListEntry~ entries
        +visible_columns / sortable_columns / column_labels
        +HashMap filter_values  « col → Vec~FilterOption~ »
        +HashMap filter_clear   « col → qs »
        +HashMap active_filters « col → Vec~valeur~ »
        +Pager list_pager
        +HashMap~col,Pager~ filter_pagers
        +Option~Pager~ filter_size_pager
        +u64 total / page / page_count / page_size
        +search / sort_by / sort_dir / sort_dir_toggle
        +rich_fields / group_actions / bulk_delete / filter_qs
        +size_qs / filter_nav_qs / filter_nav / return_qs
    }
    class ListEntry {
        +String id
        +Value values
        +RowLinks links
        +Option~String~ taken_by
        +Option~AccountSummary~ account
    }
    class Pager {
        +u64 page
        +Option~u64~ page_count  « None pour un filtre »
        +Option~String~ prev_qs / next_qs
        +u64 size + size_options + size_param
        +Vec keep  « paramètres en champs cachés »
    }
    class FilterOption {
        +String value
        +bool active
        +String qs  « bascule on/off, page=1 »
    }
    class AccountSummary {
        +&str rank
        +String rank_label
        +Vec~String~ groups
    }
    class DetailContext {
        +resource / resource_key / current_page / object_id
        +Value entry
        +Vec detail_columns  « ordre de la fiche »
        +rich_fields / list_url / links
        +Option reset_password_url
        +rank_choices / current_rank / rank_url / rights_url
        +memberships / memberships_url
        +transfer_receivers / transfer_url
        +Option~AccountSummary~ account
    }
    ListContext *-- "*" ListEntry
    ListContext *-- "*" Pager
    ListContext *-- "*" FilterOption
    ListEntry *-- "0..1" AccountSummary
    DetailContext *-- "0..1" AccountSummary
```

- Tailles : liste (`per_page`) et filtres (`fsize`) bornées à `PER_PAGE_OPTIONS`
  (10/25/50/100) ; une taille libre de l'URL est ignorée.
- `AccountSummary` (rang + groupes, lecture seule) : chargé par `account_summaries`
  ([`router/account/summary.rs`](../../../runique/src/admin/router/account/summary.rs))
  pour la liste et la fiche des comptes, en deux requêtes par page.
- `detail_columns` : colonnes de la liste dans leur ordre, puis celles du formulaire,
  dates et heures en dernier (`ModelAdmin::detail_columns`).
- `admin_page_context(req, admin, site, page, current_resource)` : une route déclarée `admin`
  reçoit le chrome (feuilles, menu avec droits, barre du haut) sans aucun droit en plus.
- La page de connexion porte un lien « ← Retour au site » (`site_url` = `view_site_href()`, soit `.view_site_url(…)`, défaut `/`).

## Middleware admin

[`admin/middleware/access.rs`](../../../runique/src/admin/middleware/access.rs)

```mermaid
sequenceDiagram
    participant R as Requête
    participant LU as load_admin_user
    participant AA as admin_access
    participant DR as declared_route_access
    participant H as handler

    R->>LU: session → user_id (retire le CurrentUser du middleware Auth)
    LU->>LU: fresh_user : compte (can_sign_in), session_is_current, load_rights
    Note over LU: pas de cache process-local (AM4 sans objet)
    LU-->>R: CurrentUser injecté si can_access_admin (rang>Lambda ‖ staff)
    Note over LU: compte valide sans accès admin → message + redirect "/" ;<br/>compte disparu ou désactivé → session fermée ; DB illisible → 503
    R->>AA: can_access_admin ?
    AA-->>AA: sinon redirect paths.login
    AA->>AA: insert AdminConstraint(user)
    Note over AA: le gate lit AdminConstraint, jamais req.user mutable
    R->>DR: routes déclarées `admin` hors préfixe
    R->>H: chrome + CRUD
```

`AdminConstraint` est `pub(crate)` : seul le middleware le pose. Le handler peut
muter `req.user` sans influencer le gate.

## History (audit)

[`auth/history.rs`](../../../runique/src/auth/history.rs) — table `eihwaz_history`. Écrit par
`log_action`, **dans la même transaction** que l'écriture (`trace` dans
[`auth/gate/save.rs`](../../../runique/src/auth/gate/save.rs)), ainsi que par les rangs, droits,
groupes, transferts et le reset de mot de passe.

```mermaid
classDiagram
    class ActionLog {
        +Pk user_id
        +&str username / resource_key / object_pk
        +&str object_repr / action
        +Option summary / batch_id
    }
    class HistoryEntry["history::Model"] {
        +i64 id
        +String resource_key / object_pk / object_repr
        +String action / username
        +Pk user_id
        +NaiveDateTime created_at
        +Option summary / batch_id
    }
    class HistoryScope {
        +&str key + String title
        +ReadableColumns readable
        +bool label_readable
    }
    ActionLog ..> HistoryEntry : log_action
    RegisteredModel ..> HistoryScope : history_scope (read plein seulement)
```

- `object_repr` : libellé figé au moment de l'action (lisible après rename/delete), max
  `OBJECT_REPR_MAX` = 255.
- Pas de FK sur `user_id` : l'audit survit à la suppression du compte (voulu, voir D2 en faux positif
  dans [anomalies.md](../../anomalies.md)).
- `history_scope` exige `can_read` : `read_own` seul n'ouvre **pas** l'historique d'une ressource
  (impossible de savoir à qui appartenait une ligne passée).

## Forms internes admin (bulk / confirm)

[`admin/builder/bulk_form.rs`](../../../runique/src/admin/builder/bulk_form.rs),
[`confirm_form.rs`](../../../runique/src/admin/builder/confirm_form.rs)

```mermaid
classDiagram
    class BulkForm~E~ {
        -Forms form
        clés des lignes + index de l'action
        +register_fields / from_form
    }
    class ConfirmForm~E~ {
        -Forms form
        aucun champ : jeton CSRF + nom
        +register_fields / from_form
    }
    class RegisteredModel {
        <<trait>>
        +bulk(req, user, site_page_size) BulkOutcome
        +create / edit / delete FormOutcome
        +reset_password Option~Pk~
    }
    class BulkOutcome {
        <<enum>>
        Updated(u64)
        Deleted(u64)
        Refused(String)
    }
    class FormOutcome {
        <<enum>>
        Show(Value)
        Saved(Option~email~)
    }
    RegisteredModel ..> BulkForm : bulk
    RegisteredModel ..> ConfirmForm : delete / reset
    RegisteredModel ..> BulkOutcome
    RegisteredModel ..> FormOutcome
```

Les actions groupées ne portent **jamais** la valeur à écrire : l'URL/form ne
nomme que l'index d'une `Action` déclarée (colonne + valeur fixées dans le builder).
Sur la table comptes, les drapeaux de rang (`RANK_FLAGS`) et `is_active` sont refusés au boot
en action groupée (`ModelAdmin::validate`).

## Router — pages spéciales

| Route | Rôle |
|-------|------|
| `…/{resource}/rank` | POST changement de rang (gate + `Rang::cibles_gerables`) |
| `…/{resource}/bulk` | action groupée |
| `…/{id}/rights` | grille de droits d'un admin ou d'un groupe |
| `…/{id}/groups` | memberships compte ↔ groupes |
| `…/{id}/transfer` | transfert de responsabilité de groupe |
| `…/{id}/reset-password` | lien reset (gate `ResetPassword`, rang protégé) |
| `…/history`, `…/history/{id}` | journal filtré par `history_scopes`, puis une entrée |

## Anomalies / notes

| ID | Note |
|----|------|
| **D2** | `user_id` history sans FK — voulu (survie audit) et documenté dans le code : faux positif |
| **D3** | Migration à ajouter : index `eihwaz_sessions(user_id)` et `eihwaz_reset_tokens(expires_at)` ; `eihwaz_history` a déjà ses index |
| **AM4** | Cache permissions process-local **supprimé** : droits relus à chaque requête admin |
| Templates | Contrat de contexte : `chrome()` injecte `resources`, `nav`, `current_user`, `stylesheets`, messages i18n ; toute variable lue par une surcharge est vérifiée au boot |
