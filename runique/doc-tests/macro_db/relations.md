# Relations de `model!{}`

Chaque relation porte son propre nom : la colonne pour `belongs_to`, le `as`
pour `has_many` et `has_one`. Un `many_to_many` n'a pas de variante dans
`Relation` : il est atteint par son `Linked`, nommé d'après son chemin,
`linked::<jonction>::[<via>::]<Colonne>`. Plusieurs relations vers un même
modèle sont donc acceptées. `Related` n'est écrit que pour un modèle visé par
une seule relation.

Les colonnes qu'une relation prend dans un autre modèle sont vérifiées à la
compilation : elles doivent exister, et être un `belongs_to` vers le bon
modèle.

## Deux `belongs_to` vers le même modèle

```rust
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            has_many: Article via author_id as written,
            has_many: Article via editor_id as edited,
        }
    }
}

mod article {
    use runique::prelude::*;

    model! {
        Article,
        table: "doc_articles",
        pk: id => i32,
        {
            author_id: int [required],
            editor_id: int [required],
        },
        relations: {
            belongs_to: User via author_id [cascade],
            belongs_to: User via editor_id [cascade],
        }
    }
}

fn main() {
    let _ = (article::Relation::AuthorId, article::Relation::EditorId);
    let _ = (user::Relation::Written, user::Relation::Edited);
}
```

Deux relations vers `user` : `Related` n'est pas écrit, il ne saurait pas
laquelle suivre.

```compile_fail,E0277
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        }
    }
}

mod article {
    use runique::prelude::*;

    model! {
        Article,
        table: "doc_articles",
        pk: id => i32,
        {
            author_id: int [required],
            editor_id: int [required],
        },
        relations: {
            belongs_to: User via author_id [cascade],
            belongs_to: User via editor_id [cascade],
        }
    }
}

fn main() {
    let _ = <article::Entity as runique::sea_orm::Related<user::Entity>>::to();
}
```

## Many-to-many vers soi-même

La table de liaison a deux colonnes vers le même modèle : `via` est celle qui
mène au modèle déclarant, `linked` celle qui mène à la cible. `via` n'est écrit
que dans ce cas, quand la jonction a plusieurs `belongs_to` vers le modèle
déclarant.

```rust
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            many_to_many: User through Follow via follower_id linked followed_id,
        }
    }
}

mod follow {
    use runique::prelude::*;

    model! {
        Follow,
        table: "doc_follows",
        pk: id => i32,
        {
            follower_id: int [required],
            followed_id: int [required],
        },
        relations: {
            belongs_to: User via follower_id [cascade],
            belongs_to: User via followed_id [cascade],
        }
    }
}

fn main() {
    let _ = user::linked::follow::follower_id::FollowedId;
}
```

## Belongs-to et has-many vers soi-même

Une relation vers le modèle lui-même n'a pas de `Related` : `find_related`
joindrait la même table deux fois sans alias. Elle a un `Linked`, du nom de sa
variante dans `Relation`.

```rust
mod category {
    use runique::prelude::*;

    model! {
        Category,
        table: "doc_categories",
        pk: id => i32,
        {
            name: text [required],
            parent_id: int [nullable],
        },
        relations: {
            belongs_to: Category via parent_id [cascade],
            has_many: Category via parent_id as children,
        }
    }
}

fn category_to_category<L>(_: L)
where
    L: runique::sea_orm::Linked<FromEntity = category::Entity, ToEntity = category::Entity>,
{
}

fn main() {
    category_to_category(category::linked::ParentId);
    category_to_category(category::linked::Children);
}
```

## Deux many-to-many par la même table de liaison

La jonction n'a qu'un `belongs_to` vers `user` : `via` n'est pas écrit.

```rust
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            many_to_many: Choice through Settings linked email_choice_id,
            many_to_many: Choice through Settings linked sms_choice_id,
        }
    }
}

mod choice {
    use runique::prelude::*;

    model! {
        Choice,
        table: "doc_choices",
        pk: id => i32,
        {
            label: text [required],
        }
    }
}

mod settings {
    use runique::prelude::*;

    model! {
        Settings,
        table: "doc_settings",
        pk: id => i32,
        {
            user_id: int [required],
            email_choice_id: int [required],
            sms_choice_id: int [required],
        },
        relations: {
            belongs_to: User via user_id [cascade],
            belongs_to: Choice via email_choice_id [cascade],
            belongs_to: Choice via sms_choice_id [cascade],
        }
    }
}

fn main() {
    let _ = (
        user::linked::settings::EmailChoiceId,
        user::linked::settings::SmsChoiceId,
    );
}
```

## Refusé : une colonne qui n'existe pas

```compile_fail
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            has_many: Article via autor_id as written,
        }
    }
}

mod article {
    use runique::prelude::*;

    model! {
        Article,
        table: "doc_articles",
        pk: id => i32,
        {
            author_id: int [required],
        },
        relations: {
            belongs_to: User via author_id [cascade],
        }
    }
}

fn main() {}
```

## Refusé : une colonne qui ne mène pas au bon modèle

`category_id` existe et porte un `belongs_to`, mais vers `category` : la
jointure relierait les mauvaises lignes. La compilation s'arrête.

```compile_fail,E0080
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            has_many: Article via category_id as written,
        }
    }
}

mod category {
    use runique::prelude::*;

    model! {
        Category,
        table: "doc_categories",
        pk: id => i32,
        {
            name: text [required],
        }
    }
}

mod article {
    use runique::prelude::*;

    model! {
        Article,
        table: "doc_articles",
        pk: id => i32,
        {
            author_id: int [required],
            category_id: int [required],
        },
        relations: {
            belongs_to: User via author_id [cascade],
            belongs_to: Category via category_id [cascade],
        }
    }
}

fn main() {}
```

Même refus pour un many-to-many dont la colonne `linked` ne mène pas à la
cible.

```compile_fail,E0080
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            many_to_many: Role through UserRole linked user_id,
        }
    }
}

mod role {
    use runique::prelude::*;

    model! {
        Role,
        table: "doc_roles",
        pk: id => i32,
        {
            name: text [required],
        }
    }
}

mod user_role {
    use runique::prelude::*;

    model! {
        UserRole,
        table: "doc_user_roles",
        pk: id => i32,
        {
            user_id: int [required],
            role_id: int [required],
        },
        relations: {
            belongs_to: User via user_id [cascade],
            belongs_to: Role via role_id [cascade],
        }
    }
}

fn main() {}
```

## Refusé : `via` manquant quand il est nécessaire

La jonction a deux `belongs_to` vers `user` : sans `via`, le chemin du retour
ne peut pas être choisi. La compilation s'arrête et demande `via`.

```compile_fail,E0080
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            many_to_many: User through Follow linked followed_id,
        }
    }
}

mod follow {
    use runique::prelude::*;

    model! {
        Follow,
        table: "doc_follows",
        pk: id => i32,
        {
            follower_id: int [required],
            followed_id: int [required],
        },
        relations: {
            belongs_to: User via follower_id [cascade],
            belongs_to: User via followed_id [cascade],
        }
    }
}

fn main() {}
```

## Refusé : `via` écrit alors qu'il est inutile

La jonction n'a qu'un `belongs_to` vers `user` : une relation ne s'écrit que
d'une façon, `via` est refusé.

```compile_fail,E0080
mod user {
    use runique::prelude::*;

    model! {
        User,
        table: "doc_users",
        pk: id => i32,
        {
            name: text [required],
        },
        relations: {
            many_to_many: Role through UserRole via user_id linked role_id,
        }
    }
}

mod role {
    use runique::prelude::*;

    model! {
        Role,
        table: "doc_roles",
        pk: id => i32,
        {
            name: text [required],
        }
    }
}

mod user_role {
    use runique::prelude::*;

    model! {
        UserRole,
        table: "doc_user_roles",
        pk: id => i32,
        {
            user_id: int [required],
            role_id: int [required],
        },
        relations: {
            belongs_to: User via user_id [cascade],
            belongs_to: Role via role_id [cascade],
        }
    }
}

fn main() {}
```
