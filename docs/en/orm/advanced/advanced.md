# Advanced: transactions, relations and the complete pattern

## Transactions

A transaction groups several writes: they all become real at `commit()`, or none does. Without `commit()`, the transaction is rolled back on its own when the handler leaves (a `return`, an error raised by `?`), with no `rollback()` to write.

### In a handler: `request.db_atomic()`

`request.db_atomic()` is only a syntax shortcut: it does exactly `request.engine.db.begin()`, SeaORM's transaction, without importing `TransactionTrait`. It is the form to use in a handler.

`ValidationForm::save` and `delete` take the connection (`&request.engine.db`) as well as the transaction (`&txn`). One form maps to one model and one `save`; the transaction ties that `save` to your other writes:

```rust
pub async fn publish(mut request: Request) -> AppResult<Response> {
    let template = "article/new.html";
    let form: ArticleForm = request.form("article");
    let form = match ValidationForm::try_form(form, &request).await {
        Ok(validated) => validated,
        Err(form) => {
            context_update!(request => { "article_form" => &form });
            return request.render(template); // nothing was opened
        }
    };

    let txn = request.db_atomic().await?;

    if let Err(form) = form.save(&txn).await {
        context_update!(request => { "article_form" => &form });
        return request.render(template); // left without commit: rollback
    }
    log::ActiveModel {
        action: Set("article published".to_string()),
        ..Default::default()
    }
    .insert(&txn)
    .await?; // error: rollback, the article is undone too

    txn.commit().await?; // the article and the log, or neither
    Ok(Redirect::to("/articles").into_response())
}
```

Inside, `save` opens its own transaction; on one already open, SeaORM makes it a savepoint. A failing `save` only cancels its own write and gives the form back with its errors; leaving without `commit()` is what cancels the rest.

**Files.** `save` moves the file between its write and the end of its savepoint. If the handler then leaves without `commit()`, the row is rolled back but the moved file stays on disk, orphaned. A row never points at a missing file. See [Fields](/docs/en/formulaire/fields).

**`admin` routes.** On a route declared `admin` in `urlpatterns!`, `save` writes through the admin's gate, which reads and writes through the connection: a form on those routes refuses a transaction (the usual refusal message). Hand it `&request.engine.db`.

### Outside a request: CLI, tasks

Without a `Request`, open the transaction on the connection directly, with `TransactionTrait` imported:

```rust
use sea_orm::TransactionTrait;

let txn = engine.db.begin().await?;

let user = users::ActiveModel {
    email: Set("test@example.com".to_string()),
    ..Default::default()
}.insert(&txn).await?;

profiles::ActiveModel {
    user_id: Set(user.id),
    ..Default::default()
}.insert(&txn).await?;

txn.commit().await?;
```

This suits a command that creates an account and its linked rows. Migrations don't go through this: `runique migration up` wraps its whole run in a single transaction under PostgreSQL and SQLite, not under MySQL. See [Migrations](/docs/en/installation/migrations).

---

## Relations

### One-to-Many

```rust
let user = users::Entity::objects.get_optional(&db, 1).await?;

if let Some(user) = user {
    let posts = user.find_related(posts::Entity)
        .all(&db)
        .await?;
}
```

### Many-to-Many

Runique creates neither the junction table nor an access method: `many_to_many` only generates the SeaORM navigation, through a junction model you declare yourself, with its two `belongs_to`. Like any model, its file is named after it (`user_role.rs`) and goes anywhere under `src/entities/`:

```rust
// user_role.rs — the junction, an ordinary model
model! {
    UserRole,
    table: "user_role",
    pk: id => Pk,
    {
        user_id: Pk [required],
        role_id: Pk [required],
    },
    relations: {
        belongs_to: users via user_id [cascade],
        belongs_to: roles via role_id [cascade],
    },
    meta: { unique_together: [(user_id, role_id)] }
}

// in the users model:
relations: {
    many_to_many: roles through user_role linked role_id,
}
```

```rust
if let Some(user) = users::Entity::objects.get_optional(&db, 1).await? {
    // always available: the path named after the junction and the column
    let roles = user.find_linked(users::linked::user_role::RoleId).all(&db).await?;
    // available when it is the only relation of users toward roles
    let roles = user.find_related(roles::Entity).all(&db).await?;
}
```

`via` (the junction's column leading back to this model) is written only when the junction has more than one `belongs_to` toward this model, as in a relation of a model toward itself. The full syntax is in [Relations](/docs/en/model/dsl).

Adding or removing a role means inserting or deleting a `user_role` row. The admin does not manage these relations yet (see [Limits](/docs/en/limites)).

---

## Complete CRUD pattern

```rust
use demo_app::entities::users;
use runique::prelude::*;
use runique::prelude::serde_json::json;
use axum::extract::Path;

async fn list_users(request: Request) -> AppResult<Response> {
    let users = users::Entity::find()
        .all(request.db())
        .await?;

    Ok(Json(json!({ "users": users })).into_response())
}

async fn get_user(
    Path(id): Path<i32>,
    request: Request,
) -> AppResult<Response> {
    match users::Entity::find_by_id(id).one(request.db()).await? {
        Some(user) => Ok(Json(json!({ "user": user })).into_response()),
        None => Ok(StatusCode::NOT_FOUND.into_response()),
    }
}

// A JSON API reads the body with `Json`: no `Request` on top (both would read
// the body). The database comes from the engine. The POST must carry the
// X-CSRF-Token header (see Extractors).
async fn create_user(
    Extension(engine): Extension<AEngine>,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<Response> {
    let user = users::ActiveModel {
        email: Set(payload.email),
        username: Set(payload.username),
        ..Default::default()
    }.insert(&engine.db).await?;

    Ok((StatusCode::CREATED, Json(json!({ "user": user }))).into_response())
}

async fn delete_user(
    Path(id): Path<i32>,
    mut request: Request,
) -> AppResult<Response> {
    let result = users::Entity::delete_by_id(id)
        .exec(request.db())
        .await?;

    if result.rows_affected > 0 {
        success!(request.notices => "User deleted");
        Ok(Redirect::to("/users").into_response())
    } else {
        Ok(StatusCode::NOT_FOUND.into_response())
    }
}
```

---

## See also

| Section | Description |
| --- | --- |
| [Manager & helpers](/docs/en/orm/manager) | `impl_objects!`, helpers |
| [CRUD Queries](/docs/en/orm/queries) | SELECT, INSERT, UPDATE, DELETE |

## Back to summary

- [ORM](/docs/en/orm)
