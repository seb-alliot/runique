# UML — macros (bdd, routeur, context, forms, template)

Module surtout déclaratif (`macro_rules!`) + quelques types support génériques.

## bdd — ORM ergonomique (`Objects` / `search!`)

[`macros/database/`](../../../runique/src/macros/database/)

```mermaid
classDiagram
    class Objects~E~ {
        -PhantomData~E~ _phantom
        +new() const
        +all / filter / exclude / filter_many / exclude_many
        +get / get_optional / get_or_404 / count
    }
    class RuniqueQueryBuilder~E~ {
        -Select~E~ query
        +all(db) / first / one / count / get_or_404
        +filter / filter_by_gate / exclude / filter_many / exclude_many
        +order_by_asc / order_by_desc / asc / desc / order_by_random / order_by_expr
        +limit / offset / join / left_join / also_related / into_select
    }
    class Queryable { <<trait>> +objects() RuniqueQueryBuilder }
    class HasLists { <<trait>> +type List }
    class ListField~O,C,V~ {
        +has(v) / has_any(vs) / has_all(vs) Condition
        +fetch_with(db, Select) [postgres]
    }
    Objects ..> RuniqueQueryBuilder : construit
    RuniqueQueryBuilder ..> Queryable
    HasLists ..> ListField : List.Champ
```

Macros associées :
- `impl_objects!` — ajoute la constante `Entity::objects` (point d'entrée `Objects<E>`) :
  `Entity::objects.filter(...).all(&db).await`.
- `search!{}` / `search_cond!` / `search_munch!` / `search_apply_op!` — DSL de filtres
  composables → `Condition` SeaORM (op `eq/like/gt/in/...`). Voir [filter.rs](../../../runique/src/macros/database/filter.rs).
  `contains` / `icontains` / `startswith` / `endswith` prennent la valeur **littéralement**
  (`%` et `_` échappés, `like_term` / `ci_like_term` de [sql_dialect.rs](../../../runique/src/db/sql_dialect.rs)) ;
  `iexact` est une égalité sans casse (`eq_ci`), plus un `LIKE` ; seuls `like` / `ilike`
  gardent la valeur comme motif. La recherche de la liste admin (`search_condition`) échappe de même (`escape_like`).
- Champs liste (3.0.0, 2026-10-06) : `search!(E => Genres has v / has_any [..] / has_all [..])`
  passe par `<<E as HasLists>::List>::Genres` (généré par `model!{}`), un `ListField` typé qui
  produit une sous-requête portable ([list.rs](../../../runique/src/macros/database/list.rs)).

## routeur — routing déclaratif

[`router/`](../../../runique/src/router/)

```mermaid
flowchart LR
    UP["urlpatterns!{ #quot;/path#quot; => view }"] --> RT[Router Axum]
    UP --> REG[register_url: nom → path reverse]
    V["view!"] --> H[handler GET/POST]
    REG --> TAG["{% link #quot;nom#quot; %} Tera"]
```

- `urlpatterns!{}` — déclare les routes (`"/x" => view, name = "…"`), peuple le
  registre d'URL nommées (reverse `{% link "nom" %}`, fonction Tera `link`).
- `view!` ([get_post.rs](../../../runique/src/router/get_post.rs)) — sépare handlers GET/POST.
- `register_url` / `router_ext` — extension du Router + enregistrement reverse.

## context / forms / template — macros

```mermaid
flowchart TB
    subgraph context
      CS[context_update! / context!]
      FL["success!/error!/info!/warning! / flash_now! (flash)"]
      IE[impl_from_error! → From pour AppError]
    end
    subgraph forms
      EK["define_enum_field! → GeneratedField + From&lt;Field&gt; for GenericField"]
      DF[delegate_to_field! → dispatch sur la variante]
      IFA["impl_form_access!(model) → register_fields+customize hook"]
    end
    subgraph template
      CT["tpl! / tpls! (const_template.rs) : include_str! des templates Runique"]
    end
```

## Anomalies / flux suspects

### 🟢 macros = génération concrète (pas d'avalage)
`search!`/`impl_objects!`/`urlpatterns!` génèrent du code concret. Les `let _ = write!` des
expansions écrivent dans des `String` (infaillible) — bénins (déjà classés).

### 🟡 Rappel F1 — `customize` câblé seulement sur `impl_form_access!(model)` — ✅ VÉRIFIÉ (voulu)
Les forms non-`model` (bras `()`) ne déclenchent pas `customize` — comportement
voulu. Arm `(model)` dupliqué mort supprimé en 2.1.21. Voir
[../forms/formulaires.md](../forms/formulaires.md).
