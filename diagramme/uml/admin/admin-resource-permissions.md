# UML — Admin 4.0 : ModelAdmin, AdminSite, gate, droits

Refonte 4.0 : plus de `AdminRegistry` / `ResourceEntry` / closures CRUD optionnelles.
Un modèle s'enregistre via un builder typé `ModelAdmin<E: ModelMeta>` ; le site
efface le type derrière `dyn RegisteredModel` ; **chaque écriture passe par le gate**
(`auth::gate`) qui délivre une preuve `Authorized<O, E>` consommée une seule fois.

Sources :
[`admin/builder/`](../../../runique/src/admin/builder/),
[`admin/router/`](../../../runique/src/admin/router/),
[`auth/gate/`](../../../runique/src/auth/gate/),
[`auth/meta.rs`](../../../runique/src/auth/meta.rs),
[`auth/permissions/`](../../../runique/src/auth/permissions/)

## Vue d'ensemble

```mermaid
classDiagram
    class AdminStaging {
        +AdminConfig config
        +bool enabled
        ~AdminSite site
        +site(f) Self
        +path / prefix / resource_order / templates…
        +page_size / filter_size / search_max_len
        +validate() Result « BuildError »
    }
    class AdminSite {
        -Vec~Box~RegisteredModel~~ models
        -Box~RegisteredModel~ accounts
        -Box~RegisteredModel~ groups
        -HashMap overridden_views  « (clé, AdminView) → chemin »
        +register(ModelAdmin) Self
        +accounts_users(ModelAdmin) Self
        ~model(key) Option~&dyn RegisteredModel~
        ~navigation(user, order) Vec~NavEntry~
        ~history_scopes(db, user) Vec~HistoryScope~
        ~check() Vec~String~
        ~model_templates() / override_view / overridden_path
    }
    class ModelAdmin~E, F~ {
        +ListConfig~E~ list
        +FormConfig~E~ form
        -Option~String~ title
        -ModelTemplates templates
        -bool custom_form
        +new() / with_form~G~() / title() / list() / form() / templates()
        ~validate() Result « String »
    }
    class RegisteredModel {
        <<trait async>>
        +key() / pk_column() / title() / check() / boot_summary()
        +templates() / visible_to(user) bool
        +rights(user) CrudAction
        +list / detail / detail_order / create / edit / delete / bulk
        +reset_password / history_scope / count_query
        +keeps_account_rules() / is_account_table() / grid_columns()
    }
    class ModelMeta {
        <<trait>>
        +const KEY
        +const OWNER / SECRET / LABEL / LISTS
        +const IS_ACCOUNT_TABLE / IS_FRAMEWORK_TABLE
        +type Form
        +schema() ModelSchema
    }
    AdminStaging *-- AdminSite
    AdminStaging *-- AdminConfig
    AdminSite o-- "*" RegisteredModel
    ModelAdmin ..|> RegisteredModel : impl for E
    ModelAdmin ..> ModelMeta : borne de E,
```

`AdminSite::default()` pose déjà l'admin des comptes (`eihwaz_users`) et des groupes
(`eihwaz_groupes`). Un projet ne peut remplacer les comptes que via
`accounts_users()` (un `register` sous la même clé est refusé au boot). `F` vaut par défaut
`E::Form` ; `with_form::<G>()` en pose un autre.

## ListConfig & FormConfig (déclaratif, typé colonnes)

```mermaid
classDiagram
    class ListConfig~E~ {
        -Vec~Column~ display / links / sortable / filter / search
        -Vec~(Column,Order)~ ordering
        -Option~u64~ per_page / filter_size
        ~Option~String~ search_help / empty_value
        ~Vec~Action~ actions
        +display / links / sortable / ordering / search / filter
        +per_page / filter_size / action / empty_value / search_help
        ~page_size(query, site) / filter_page_size(query, site)
        ~validate() / select(…) / resolve_sort / resolve_search / resolve_filters
    }
    class Action~E~ {
        ~Column col
        ~Value value
        ~String label
    }
    class ListQuery {
        +u64 page
        +Option sort_by / sort_dir / search
        +Vec~(col,value)~ filters  « plusieurs valeurs par colonne »
        +Option~u64~ per_page / filter_size  « ∈ PER_PAGE_OPTIONS »
        +Vec~(col,u64)~ filter_pages  « fpage_{col} »
        +from_params(Vec~(k,v)~, max_len)
    }
    class FormConfig~E~ {
        -Vec~Column~ fields / readonly / create_only
        -Vec~(Column,String)~ labels
        +fields / readonly / create_only / labels
        ~writable_on_create(name) / writable_on_edit(name)
        ~read_columns() / validate()
    }
    class ListPage {
        +Vec columns / sortable / rows
        +u64 total / page / page_size
        +Vec~ListFilter~ filters
        +Vec~OfferedAction~ actions  « index + label »
    }
    class ListFilter {
        +&str column
        +Vec~String~ values
        +u64 page / size
        +bool has_next
    }
    ListConfig --> Action
    ListPage *-- "*" ListFilter
    ListConfig ..> ListQuery : résout
    ModelAdmin *-- ListConfig
    ModelAdmin *-- FormConfig
    RegisteredModel ..> ListPage : list()
```

Rien de l'URL n'est crédible : `ListQuery` ne fait que parser ; `ListConfig` décide
quelles colonnes un nom peut atteindre (tri, filtre, recherche). Bornes de l'URL :
taille de page et de filtre ∈ `PER_PAGE_OPTIONS` (10/25/50/100), au plus
`FILTER_CHOSEN_MAX` (100) valeurs par filtre, offset de page plafonné à `i64::MAX`,
recherche de moins de `SEARCH_MIN_LEN` (3) caractères ignorée, puis tronquée à
`search_max_len`. Plusieurs valeurs d'une
colonne = OU, plusieurs colonnes = ET. Taille effective : URL > `.list(|l| l.per_page(n))`
> `AdminStaging::page_size` ; même chaîne pour `filter_size` (défaut `FILTER_PAGE_SIZE` = 10). Les secrets
(`ModelMeta::SECRET`) et les flags de rang (`is_superuser` / `is_dirigeant` /
`is_admin`) sont refusés dès `ModelAdmin::validate()`.

## Gate — preuves typées (source unique d'autorisation)

```mermaid
classDiagram
    class GateCtx {
        +&ADb db
        +&CurrentUser user
    }
    class AdminOperation {
        <<trait>>
        +const CRUD_NATURE
        +const RIGHT / RIGHT_OWN
        +const PROTECTS_RANK
    }
    class List
    class View
    class Create
    class Update
    class Delete
    class ResetPassword
    class Authorized~O,E~ {
        -Option~PkOf~E~~ id
        -Condition conditions
        -ReadableColumns readable
        +id() / readable()
        ~into_parts()  « consommé »
    }
    class ReadableIds~E~ {
        +ids() &[PkOf~E~]
    }
    class WritesLinks~E~ {
        <<trait>>
        Authorized~Create,E~ / Authorized~Update,E~
    }
    class Refusal {
        -bool linked
        ~reason() « tests »
        +message() String
    }
    class CrudAction {
        +can_create/read/read_own
        +can_update/update_own
        +can_delete/delete_own
        +is_superuser
        +resolve(user, key) Self
        +has(Crud) bool
    }
    class Scope~E~ {
        <<enum>>
        All
        Own(Column, Pk)
    }
    AdminOperation <|.. List
    AdminOperation <|.. View
    AdminOperation <|.. Create
    AdminOperation <|.. Update
    AdminOperation <|.. Delete
    AdminOperation <|.. ResetPassword
    GateCtx ..> Authorized : authorize_create / _list / _view / _row
    Authorized ..> Refusal : Err
    CrudAction ..> Scope
```

Niveaux, dans l'ordre (tout « non » → même `Refusal`) :

1. **Plancher Runique** — tables framework, secrets, comptes superuser, rangs ;
2. **Droits du compte** — rang ou groupes (`CrudAction` / `ColumnRights`) ;
3. **Règles métier du projet** — annoncées dans `auth/gate/mod.rs`, mais aucune API ne permet
   d'en déclarer : voir **A7** dans [anomalies.md](../../anomalies.md).

Lire une ressource demande une colonne lisible : `authorize_list` / `authorize_view`
appellent `readable_columns` (`gate/check.rs`), qui refuse (`NoReadableColumn`) quand aucune
colonne hors clé n'est lisible — « a page of bare keys shows nothing ». Un droit `can_read`
posé au **niveau table sans aucune colonne** cochée donne donc une liste **refusée** : la
ressource reste dans la nav (`visible_to` passe sur le droit table), mais la liste et le détail
sont refusés. Comportement voulu, pas une anomalie.

`Authorized` n'est ni `Clone` ni `Copy` : une écriture le consomme. Son
constructeur et `into_parts` sont `pub(in crate::auth::gate)` — un court-circuit hors du module
apparaît comme un changement de visibilité en revue.

## Rang & résolution des droits

```mermaid
classDiagram
    class Rang {
        <<enum>>
        Lambda
        Admin
        Dirigeant
        Superuser
        ~of(is_superuser, is_dirigeant, is_admin) Self
        ~cibles_gerables() Option~Condition~
        « From &user Model »
    }
    class CurrentUser {
        +Pk id
        +String username
        +Rang rang
        +Vec~Groupe~ groupes
        +Vec~Permission~ droits
        +rights_on(key) Rights
        +can_access_resource(key) bool
        +can_access_admin() bool
        +is_staff() bool
    }
    class Rights {
        +CrudAction crud
        +ColumnRights columns
    }
    class ColumnRights {
        <<enum>>
        All
        Only(Vec~ColumnRight~)
        +readable() ReadableColumns
        +can_create(col) / can_update(col)
    }
    class Permission {
        +String resource_key
        +can_create / can_read / can_read_own
        +can_update / can_update_own
        +can_delete / can_delete_own
        +Vec~ColumnRight~ colonnes
    }
    CurrentUser --> Rang
    CurrentUser --> Permission
    CurrentUser ..> Rights : rights_on
    Rights *-- CrudAction
    Rights *-- ColumnRights
```

| Rang | Source des droits |
|------|-------------------|
| Superuser | tout (`is_superuser` bypass) |
| Dirigeant | tout sauf bypass superuser |
| Admin | grille posée sur **son compte** (`droits`, `user_id` dans `eihwaz_groupes_droits`) |
| Lambda | union des **groupes** ; **jamais** sur une table framework (`FRAMEWORK_KEYS`) |

`is_staff` n'est plus un flag user : c'est un flag **groupe**. Un lambda entre
dans l'admin s'il appartient à au moins un groupe `is_staff`.

## Router admin (routes générées + couches)

```mermaid
classDiagram
    class AdminPaths {
        +login / dashboard / logout
        +list / detail / create / edit / delete
        +bulk / rank / reset_password
        +rights / group_select / groups / transfer
        +history / history_entry / toggle_template
        +list_of(key) / detail_of(site,key,id) / groups_of / history_entry_of
    }
    class AdminState {
        +Arc~AdminConfig~ config
        +Option~Arc~LoginGuard~~ login_guard
        +AdminPaths paths
        +Arc~PageSheets~ sheets
    }
    class AdminView {
        <<enum>>
        Detail
        Standalone
    }
    class build_admin_router {
        <<fn>>
        login public (POST derrière rate_limit si configuré)
        protégé + généré : admin_access
        le tout : load_admin_user
        routes déclarées : declared_route_access
        couches : X-Robots-Tag noindex, Cache-Control no-store
    }
    build_admin_router ..> AdminState
    build_admin_router ..> AdminPaths
    build_admin_router ..> AdminSite
```

Routes modèle (extrait) : `{prefix}/{resource}/list|create|bulk`,
`{prefix}/{resource}/{id}/detail|edit|delete|reset-password|rights|groups|transfer`,
plus history, rank, group_select. Les handlers ne font que router : auth,
`CurrentUser`, `AdminConstraint` et chrome viennent des layers.

## Flux d'une page liste (résumé)

```mermaid
sequenceDiagram
    participant MW as admin_access
    participant H as list_view
    participant S as AdminSite
    participant M as dyn RegisteredModel
    participant G as gate (authorize_list)
    participant DB as DB

    MW->>MW: load_admin_user + can_access_admin
    MW->>MW: insert AdminConstraint(user)
    H->>S: model(resource)
    H->>M: list(db, user, ListQuery, page_size, filter_size)
    M->>G: authorize_list → Authorized~List,E~
    G-->>M: proof + Scope + ReadableColumns
    M->>DB: SELECT filtré (conditions du proof)
    M->>DB: une page de valeurs par filtre (scope du proof)
    M-->>H: ListPage
    opt table des comptes
        H->>DB: account_summaries(ids) — rang + groupes
    end
    H->>H: Pager / FilterOption + chrome + template list
```

## Anomalies / flux suspects

| ID | Observation | Statut |
|----|-------------|--------|
| **A1/A2** (closures Option no-op / own_field) | Architecture 3.x — **disparue**. Plus de closures CRUD ; ownership = `ModelMeta::OWNER` + preuves gate | ✅ sans objet en 4.0 |
| **A3** (`list_filter` builtins sans `filter_fn`) | Plus de builtins manuels ni `filter_fn` : filtres = `ListConfig::filter` + valeurs lues en base sous le scope du proof | ✅ sans objet |
| **A7** (pas de `get_queryset`) | Le 3ᵉ niveau (règles métier restrictives) n'est annoncé que dans les commentaires du gate ; aucune API publique. `Scope::All` évoque un « business filter » inexistant | 🟡 fonctionnalité annoncée non écrite (voir anomalies.md) |
| **Gate** | Preuve non clonable + `WHERE` rejoué à l'écriture → TOCTOU d'une ligne concurrente = refus (0 row), pas d'écriture fantôme | design voulu |
| **can_read_own** | Colonne présente en base (`eihwaz_groupes_droits.can_read_own`), lue dans la grille (`read_own`) et reportée par `CrudAction::from(&Permission)`. Commentaire du champ `CrudAction::can_read_own` corrigé le 2026-12-13 | ✅ |
| **NoReadableColumn** | Droit `read` table sans colonne lisible → liste/détail refusés, ressource visible en nav | voulu (doc permissions) |

Voir aussi [admin-complements.md](admin-complements.md) (templates, history, middleware)
et [../auth/authentification.md](../auth/authentification.md).
