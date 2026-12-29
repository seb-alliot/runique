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
        +u64 page_size
        +u64 filter_size
        +usize search_max_len
        +Option~ResetLinkConfig~ reset_link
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
        +site(f)
        +with_rate_limiter / with_login_guard
        +page_size / filter_size / search_max_len
        +site_title / resource_order / view_site_url
        +sitemap / no_robots_txt / enable / disable
        +validate() Result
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

## Composants, blocs et feuilles de style

[`component/`](../../../runique/src/component/), [`admin/template/`](../../../runique/src/admin/template/)

Une page de l'admin ne se remplace plus par un fichier : le projet remplace un **composant**
(`with_component`) ou compose un **bloc** (`with_block`), pour tout l'admin sur le builder, ou pour
un seul modèle sur son `ModelAdmin`.

```mermaid
classDiagram
    class Replacements {
        ~Vec replaced  « composant → contenu »
        ~Vec composed  « bloc → parties »
        ~Vec models  « modèle → Replacements »
        ~written() Vec~Written~
        ~check_contents / check_signatures / check_bodies
    }
    class ComponentKey { <<trait>> }
    class BlockKey { <<trait>> }
    class AdminComponent["component::admin::Component"] {
        <<enum>> Badge, Pager, NavItem, Value…
    }
    class AdminBlock["component::admin::Block"] {
        <<enum>> Navbar, ListTable, DetailFields, Form…
    }
    class Part {
        -Kind  « Runique, own ou named »
    }
    class Written {
        ~Component component
        ~String name / content
        ~Version version
        ~bool replaced / changed
    }
    class Version { <<enum>> Common / Model / Choice }
    class Page {
        <<enum>>
        Login Dashboard List Create Edit Detail
        History HistoryDiff Rights Transfer
    }
    class Calls {
        ~shown_on(page, model) Vec~Shown~
        ~check_models(components, site, replaced)
    }
    class PageSheets {
        ~build(…)
        ~without_integrity()  « dev »
        ~of(page, key) &[ServedStylesheet]
    }
    ComponentKey <|-- BlockKey
    ComponentKey <|.. AdminComponent
    BlockKey <|.. AdminBlock
    Replacements ..> Written : written()
    Written *-- Version
    AdminBlock ..> Part : parties
    Calls ..> Written
    Calls ..> Page
    PageSheets ..> Calls : feuilles des composants affichés
```

Les feuilles de style d'une page sont celles des composants qu'elle affiche. Elles sont résolues et
hashées **au boot** (`PageSheets`), sans `integrity` en développement (`without_integrity`), et
servies par page + ressource courante.

### Contrôles des surcharges au boot

Toujours actifs quand l'admin est activé, **quel que soit `RUNIQUE_ENV` ou `DEBUG`**
([`app/builder/templates.rs`](../../../runique/src/app/builder/templates.rs),
[`app/builder/routes.rs`](../../../runique/src/app/builder/routes.rs)) :

```mermaid
sequenceDiagram
    participant B as build()
    participant C as closed
    participant R as Replacements
    participant T as TemplateLoader
    participant K as Calls
    participant E as Trial

    Note over B: add_admin_models
    B->>C: check_files(config)
    Note over C: fichier portant le nom d'un template de l'admin → refus, avec la clé à utiliser
    B->>R: add_model(clé, composants du modèle)
    Note over B: load_templates
    B->>R: check_contents()
    B->>T: init_with_integrity
    B->>R: check_signatures(Runique seul, chargé)
    Note over R: paramètres différents de ceux de Runique → refus
    B->>R: check_bodies(chargé)
    Note over R: variable lue sans être déclarée → refus
    Note over B: check_admin_models
    B->>K: check_models(composants, site, fiches remplacées)
    Note over K: composant changé pour un modèle, mais absent de ses pages → refus
    Note over B: router_admin, seulement si un composant a changé
    B->>E: prepare puis run
    Note over E: chaque page concernée rendue une fois avec des exemples ; l'erreur nomme le composant et la page
```

Les variables qu'un composant peut lire sur la page qui l'affiche (`@nom`), avec leur type, sont
listées dans [`template/keys.rs`](../../../runique/src/admin/template/keys.rs).

### Contexte des pages (contrat des templates)

[`admin/router/context/mod.rs`](../../../runique/src/admin/router/context/mod.rs)

```mermaid
classDiagram
    class ListContext {
        +resource / resource_links / current_page
        +bool has_entries / table_empty
        +ListSearch list_search
        +FilterPanel filters
        +BulkBar bulk
        +Vec~ListColumn~ columns
        +Vec~SortLink~ sorts
        +Vec~ListEntry~ entries
        +Pager list_pager
        +u64 total
        +String return_query
    }
    class ListSearch { +list_url / search / hidden / clear_search_query }
    class ListColumn { +key / label / rich }
    class SortLink { +label / qs / active / descending }
    class BulkBar { +action / actions / delete / return_query }
    class FilterPanel {
        +shown / resource_key / list_url / active_count
        +Option~Pager~ size
        +Vec~FilterGroup~ groups
    }
    class FilterGroup {
        +column / label / clear
        +Vec~FilterOption~ options
        +Pager pager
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
        +Option~String~ previous_page_query / next_page_query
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
        +DetailActions actions
        +DetailSheet sheet
        +Option~Memberships~ memberships
        +Option~TransferChoice~ transfer
        +Option~String~ delete_url
    }
    class DetailActions {
        +list_url / edit / reset_password / rights
        +Option~RankForm~ rank
    }
    class DetailSheet {
        +String object_id
        +Vec~DetailField~ fields  « ordre de la fiche »
        +Option~AccountSummary~ account
    }
    class DetailField { +key / label / value / rich / secret }
    class RankForm { +action / object_id / choices / current }
    class Memberships { +action / groups }
    ListContext *-- "*" ListEntry
    ListContext *-- "*" ListColumn
    ListContext *-- "*" SortLink
    ListContext *-- ListSearch
    ListContext *-- BulkBar
    ListContext *-- Pager
    ListContext *-- FilterPanel
    FilterPanel *-- "*" FilterGroup
    FilterGroup *-- "*" FilterOption
    ListEntry *-- "0..1" AccountSummary
    DetailContext *-- DetailActions
    DetailContext *-- DetailSheet
    DetailContext *-- "0..1" Memberships
    DetailActions *-- "0..1" RankForm
    DetailSheet *-- "*" DetailField
    DetailSheet *-- "0..1" AccountSummary
```

- Tailles : liste (`per_page`) et filtres (`fsize`) bornées à `PER_PAGE_OPTIONS`
  (10/25/50/100) ; une taille libre de l'URL est ignorée.
- `AccountSummary` (rang + groupes, lecture seule) : chargé par `account_summaries`
  ([`router/account/summary.rs`](../../../runique/src/admin/router/account/summary.rs))
  pour la liste et la fiche des comptes, en deux requêtes par page.
- Champs de la fiche (`DetailSheet.fields`) : colonnes de la liste dans leur ordre, puis celles du formulaire,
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
    LU-->>R: CurrentUser injecté si can_access_admin (rank>Member ‖ staff)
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
[`auth/gate/write/save.rs`](../../../runique/src/auth/gate/write/save.rs)), ainsi que par les rangs, droits,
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
| `…/{resource}/rank` | POST changement de rang (gate + `Rank::manageable_accounts`) |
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
| Templates | Contrat de contexte : `chrome()` injecte `resources`, `nav`, `current_user`, `stylesheets`, messages i18n ; toute variable lue par un composant remplacé est vérifiée au boot |
