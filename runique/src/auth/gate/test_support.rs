//! Test fixtures for the gate: proofs come from the real gate, never from
//! an opened `Authorized::new`.

/// A `notes` table with an owner column, `eihwaz_users` with one account per
/// rank: superuser `pk(30)`, member `pk(31)`, director `pk(32)`, admin
/// `pk(33)`. Notes: 1 owned by `pk(10)`, 2 owned by `pk(20)`, 3 without owner.
#[cfg(feature = "sqlite")]
pub(crate) mod fixtures {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};

    use crate::{aliases::ADb, auth::user::current_user::CurrentUser, schema::pk_type::Pk};

    pub(crate) mod note {
        use sea_orm::entity::prelude::*;

        use crate::schema::pk_type::Pk;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "notes")]
        pub struct Model {
            #[sea_orm(primary_key)]
            pub id: i32,
            pub owner_id: Option<Pk>,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}

        impl ActiveModelBehavior for ActiveModel {}
    }
    /// The notes' admin form: the owner, typed like the key it points to.
    #[derive(serde::Serialize, Debug, Clone)]
    #[serde(transparent)]
    pub struct NoteForm {
        pub form: crate::forms::form::Forms,
    }

    impl crate::forms::traits::runique_form::FormAccess for NoteForm {
        fn register_fields(form: &mut crate::forms::form::Forms) {
            #[cfg(feature = "pk-uuid")]
            form.field(&crate::forms::fields::UUIDField::new("owner_id"));
            #[cfg(not(feature = "pk-uuid"))]
            form.field(&crate::forms::fields::NumericField::integer("owner_id"));
        }
        crate::impl_form_access!();
    }

    impl crate::forms::traits::runique_form::RuniqueForm for NoteForm {}

    impl crate::forms::FormEntity for NoteForm {
        type Entity = note::Entity;
    }

    impl crate::auth::model_meta::ModelMeta for note::Entity {
        const KEY: &'static str = "notes";
        type Form = NoteForm;
        const OWNER: Option<note::Column> = Some(note::Column::OwnerId);
        fn schema() -> &'static crate::schema::ModelSchema {
            static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
                std::sync::LazyLock::new(|| {
                    crate::schema::ModelSchema::new("Note")
                        .table_name("notes")
                        .primary_key(
                            crate::schema::PrimaryKeyDef::new("id")
                                .i32()
                                .auto_increment(),
                        )
                        .column(
                            crate::schema::ColumnDef::new("owner_id")
                                .integer()
                                .nullable(),
                        )
                        .build()
                        .unwrap()
                });
            &SCHEMA
        }
    }

    #[cfg(feature = "pk-uuid")]
    pub(crate) fn pk(n: u8) -> Pk {
        uuid::Uuid::from_u128(n as u128)
    }
    #[cfg(not(feature = "pk-uuid"))]
    pub(crate) fn pk(n: u8) -> Pk {
        n.into()
    }

    pub(crate) async fn db() -> ADb {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
        conn.execute(&schema.create_table_from_entity(note::Entity))
            .await
            .unwrap();
        conn.execute(&schema.create_table_from_entity(crate::auth::user::Entity))
            .await
            .unwrap();
        // Every gated write leaves its history row in the same transaction.
        conn.execute(&crate::table_runique::create_eihwaz_history_table())
            .await
            .unwrap();
        for (id, owner) in [(1, Some(pk(10))), (2, Some(pk(20))), (3, None)] {
            note::ActiveModel {
                id: Set(id),
                owner_id: Set(owner),
            }
            .insert(&conn)
            .await
            .unwrap();
        }
        // (superuser, director, admin)
        for (id, name, (su, director, admin)) in [
            (pk(30), "crawler", (true, false, false)),
            (pk(31), "member", (false, false, false)),
            (pk(32), "boss", (false, true, false)),
            (pk(33), "delegate", (false, false, true)),
        ] {
            crate::auth::user::ActiveModel {
                id: Set(id),
                username: Set(name.into()),
                email: Set(format!("{name}@example.com")),
                password: Set("x".into()),
                is_active: Set(false),
                is_director: Set(director),
                is_admin: Set(admin),
                is_superuser: Set(su),
                ..Default::default()
            }
            .insert(&conn)
            .await
            .unwrap();
        }
        ADb::from_connection(conn)
    }

    /// A staff member whose only group grants `rights` on `resource`, every
    /// column of the fixtures' tables ticked: a table-level test reads as it
    /// always did, a column test sets its own `columns`.
    pub(crate) fn staff(id: Pk, resource: &str, rights: [bool; 7]) -> CurrentUser {
        use sea_orm::{IdenStatic, Iterable};

        use crate::auth::permissions::{ColumnRight, Group, Permission};
        let [c, r, ro, u, d, uo, dw] = rights;
        let columns = note::Column::iter()
            .map(|col| col.as_str())
            .chain(crate::auth::user::Column::iter().map(|col| col.as_str()))
            .map(|name| ColumnRight {
                column_name: name.into(),
                can_read: true,
                can_create: true,
                can_update: true,
            })
            .collect();
        CurrentUser {
            id,
            username: "staff".into(),
            rank: crate::auth::permissions::rank::Rank::Member,
            groups: vec![Group {
                id: 0,
                name: "g".into(),
                is_staff: true,
                permissions: vec![Permission {
                    resource_key: resource.into(),
                    crud: crate::auth::permissions::rights::CrudAction {
                        can_create: c,
                        can_read: r,
                        can_read_own: ro,
                        can_update: u,
                        can_delete: d,
                        can_update_own: uo,
                        can_delete_own: dw,
                    },
                    columns,
                }],
            }],
            rights: Vec::new(),
        }
    }

    /// `db()` with the groups' tables, every account active, and group 1
    /// "g" answered for by `manager`.
    #[cfg(feature = "admin")]
    pub(crate) async fn groups_db(manager: Pk) -> ADb {
        use crate::auth::permissions::{group, group_rights, user_groups};
        let db = db().await;
        let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
        for table in [
            schema.create_table_from_entity(group::Entity),
            schema.create_table_from_entity(group_rights::Entity),
            schema.create_table_from_entity(user_groups::Entity),
        ] {
            db.execute(&table).await.unwrap();
        }
        use sea_orm::{EntityTrait, sea_query::Expr};
        crate::auth::user::Entity::update_many()
            .col_expr(crate::auth::user::Column::IsActive, Expr::value(true))
            .exec(&db)
            .await
            .unwrap();
        group::ActiveModel {
            id: Set(1),
            name: Set("g".into()),
            is_staff: Set(true),
            manager_id: Set(manager),
            taken_back_by: Set(None),
            is_active: Set(true),
        }
        .insert(&db)
        .await
        .unwrap();
        db
    }

    /// Who answers for group 1 of `groups_db`.
    #[cfg(feature = "admin")]
    pub(crate) async fn manager(db: &ADb) -> Pk {
        use sea_orm::EntityTrait;
        crate::auth::permissions::group::Entity::find_by_id(1)
            .one(db)
            .await
            .unwrap()
            .unwrap()
            .manager_id
    }

    /// Account `pk(n)` as the base stores it, its three flags those of `rank`.
    #[cfg(feature = "admin")]
    pub(crate) fn account(
        n: u8,
        rank: crate::auth::permissions::rank::Rank,
    ) -> crate::auth::user::Model {
        use crate::auth::permissions::rank::Rank;
        crate::auth::user::Model {
            id: pk(n),
            username: format!("u{n}"),
            email: format!("u{n}@example.com"),
            password: "x".into(),
            is_active: true,
            is_director: rank == Rank::Director,
            is_admin: rank == Rank::Admin,
            is_superuser: rank == Rank::Superuser,
            created_at: None,
            updated_at: None,
            activated_at: None,
            session_version: 0,
        }
    }

    /// Account `pk(n)` as signed in with rank `rank`, no group of its own.
    pub(crate) fn as_rank(n: u8, rank: crate::auth::permissions::rank::Rank) -> CurrentUser {
        CurrentUser {
            id: pk(n),
            username: format!("u{n}"),
            rank,
            groups: Vec::new(),
            rights: Vec::new(),
        }
    }
}
