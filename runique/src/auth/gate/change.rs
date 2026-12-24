//! The columns a gated write sets, read from a validated form: Runique's
//! floor first, then the account's rights, then each field's own value.
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Iterable, PrimaryKeyToColumn};

use crate::{
    auth::{meta::ModelMeta, permissions::rights::ColumnRights},
    forms::{
        data::column_value::{column_value, null_value, whole_second},
        form::{Forms, ReplacedFiles},
    },
    translation::t,
};

/// Creating the row or updating it: the rights and the floor differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowWrite {
    Create,
    Update,
}

/// Whether the write sets the model's secret columns. The admin never does;
/// a form of the site writes every field it declares, a password field only
/// as the hash it made, its `to_value` never giving the text typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Secrets {
    Skip,
    Write,
}

/// The fields the write refused, with the reason, to show on the form.
pub(crate) type FieldErrors = Vec<(String, String)>;

/// The `ActiveModel` of `E` that `form` may write as `kind`. A column stays
/// `NotSet` when it is secret and `secrets` skips them, the key of an updated
/// row, not allowed by `rights`, or neither a field of the form nor a value
/// the code gave it through `add_value`.
pub(crate) fn changes<E: ModelMeta>(
    form: &Forms,
    rights: &ColumnRights,
    kind: RowWrite,
    secrets: Secrets,
) -> Result<E::ActiveModel, FieldErrors> {
    let mut model = <E::ActiveModel as ActiveModelTrait>::default();
    let mut errors = FieldErrors::new();
    for column in E::Column::iter() {
        let name = column.json_key();
        if (secrets == Secrets::Skip && E::SECRET.iter().any(|c| c.json_key() == name))
            || (kind == RowWrite::Update && is_primary_key::<E>(name))
        {
            continue;
        }
        let allowed = match kind {
            RowWrite::Create => rights.can_create(name),
            RowWrite::Update => rights.can_update(name),
        };
        let def = column.def();
        let read = match form.fields().get(name) {
            _ if !allowed => continue,
            Some(field) if field.is_locked() => continue,
            Some(field) => match field.to_value() {
                Ok(None) if field.keeps_when_empty() => continue,
                read => read,
            },
            None => match form.code_values.get(name) {
                Some(raw) if raw.is_empty() => Ok(None),
                Some(raw) => column_value(def.get_column_type(), raw).map(Some),
                None => continue,
            },
        };
        let value = match read {
            Ok(Some(value)) => value,
            Ok(None) if def.is_null() => match null_value(def.get_column_type()) {
                Some(null) => null,
                None => {
                    errors.push((
                        name.to_string(),
                        t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE)
                            .into_owned(),
                    ));
                    continue;
                }
            },
            // Not nullable: the database keeps its value, or applies its
            // default, or refuses the insert.
            Ok(None) => continue,

            Err(message) => {
                errors.push((name.to_string(), message));
                continue;
            }
        };
        if model.try_set(column, value).is_err() {
            errors.push((
                name.to_string(),
                t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned(),
            ));
        }
    }

    if errors.is_empty() {
        Ok(model)
    } else {
        Err(errors)
    }
}

/// What `old` held in the text columns `model` sets to another value: the
/// stored files an update takes the place of, for the form's file fields
/// (`write_replacing_uploads`). Only a column this write really changes: one
/// the account's rights or a locked field left `NotSet` is never listed, so
/// its file is never removed.
pub(crate) fn replaced_files<E: EntityTrait>(
    old: &E::Model,
    model: &E::ActiveModel,
) -> ReplacedFiles {
    use sea_orm::{ActiveValue, ModelTrait, Value};

    E::Column::iter()
        .filter_map(|column| {
            let Value::String(Some(stored)) = old.get(column) else {
                return None;
            };
            let ActiveValue::Set(new) = model.get(column) else {
                return None;
            };
            let unchanged = matches!(&new, Value::String(Some(text)) if *text == stored);
            (!unchanged && !stored.trim().is_empty())
                .then(|| (column.json_key().to_string(), stored))
        })
        .collect()
}

/// Leaves `NotSet` each time column of `sent` (`Forms::sent_to_the_second`)
/// that differs from `old` only by the fraction of a second: the input doesn't
/// show it, so the page sends back a time nobody changed without it.
pub(crate) fn keep_fractions<E: EntityTrait>(
    old: &E::Model,
    model: &mut E::ActiveModel,
    sent: &[String],
) {
    use sea_orm::{ActiveValue, ModelTrait};

    for column in E::Column::iter() {
        if !sent.iter().any(|name| name.as_str() == column.json_key()) {
            continue;
        }
        let ActiveValue::Set(new) = model.get(column) else {
            continue;
        };
        let stored = old.get(column);
        if stored != new && whole_second(&stored) == Some(new) {
            model.not_set(column);
        }
    }
}

/// Gives each field of `form` the type of its column in `E`: it then validates
/// and reads as that column does. Untyped, an integer reads as `i64`, which an
/// `i32` column refuses whatever the value.
#[cfg(any(feature = "admin", test))]
pub(crate) fn type_fields<E: EntityTrait>(form: &mut Forms) {
    for column in E::Column::iter() {
        if let Some(field) = form.field_mut(column.json_key()) {
            field.apply_column_type(column.def().get_column_type());
        }
    }
}

fn is_primary_key<E: EntityTrait>(name: &str) -> bool {
    E::PrimaryKey::iter().any(|key| key.into_column().json_key() == name)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sea_orm::{ActiveValue, Value};

    use super::*;
    use crate::{
        auth::permissions::ColumnRight,
        forms::fields::{MediaField, NumericField, TextField},
    };

    mod item {
        use sea_orm::entity::prelude::*;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "chg_items")]
        pub struct Model {
            #[sea_orm(primary_key, auto_increment = false)]
            pub id: i32,
            pub secret: String,
            pub nick: Option<String>,
            pub score: Option<i32>,
            pub born: Option<Date>,
            pub title: String,
            pub pass: Option<String>,
            pub avatar: Option<String>,
            // A column type no field fills: its NULL can't be typed.
            #[sea_orm(column_type = "Inet")]
            pub addr: Option<String>,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}

        impl ActiveModelBehavior for ActiveModel {}
    }

    #[derive(serde::Serialize, Debug, Clone)]
    #[serde(transparent)]
    pub struct ItemForm {
        form: Forms,
    }

    impl crate::forms::traits::runique_form::FormAccess for ItemForm {
        fn register_fields(_form: &mut Forms) {}
        crate::impl_form_access!();
    }

    impl crate::forms::traits::runique_form::RuniqueForm for ItemForm {}

    impl crate::forms::FormEntity for ItemForm {
        type Entity = item::Entity;
    }

    impl ModelMeta for item::Entity {
        const KEY: &'static str = "chg_items";
        type Form = ItemForm;
        const SECRET: &'static [item::Column] = &[item::Column::Secret];
        fn schema() -> crate::schema::ModelSchema {
            crate::schema::ModelSchema::new("Item")
                .table_name("chg_items")
                .primary_key(crate::schema::PrimaryKeyDef::new("id").i32())
                .build()
                .unwrap()
        }
    }

    use item::{Column as C, Entity as E};

    /// Every column of the entity as a field, typed like its column.
    fn full_form() -> Forms {
        let mut form = Forms::new("");
        form.field(&NumericField::integer("id"));
        form.field(&TextField::text("secret"));
        form.field(&TextField::text("nick"));
        form.field(&NumericField::integer("score"));
        form.field(&TextField::text("born"));
        form.field(&TextField::text("title"));
        form.field(&TextField::password("pass"));
        form.field(&MediaField::image("avatar"));
        type_fields(&mut form);
        form
    }

    fn type_fields(form: &mut Forms) {
        for column in <C as sea_orm::Iterable>::iter() {
            let name = sea_orm::IdenStatic::as_str(&column);
            if let Some(field) = form.field_mut(name) {
                field.apply_column_type(sea_orm::ColumnTrait::def(&column).get_column_type());
            }
        }
    }

    fn with(mut form: Forms, values: &[(&str, &str)]) -> Forms {
        for (name, value) in values {
            form.add_value(name, value);
        }
        form
    }

    fn only(ticks: &[(&str, bool, bool)]) -> ColumnRights {
        ColumnRights::Only(
            ticks
                .iter()
                .map(|(name, create, update)| ColumnRight {
                    colonne: (*name).into(),
                    can_read: true,
                    can_create: *create,
                    can_update: *update,
                })
                .collect(),
        )
    }

    fn built(
        form: &Forms,
        rights: &ColumnRights,
        kind: RowWrite,
    ) -> <E as EntityTrait>::ActiveModel {
        changes::<E>(form, rights, kind, Secrets::Skip).unwrap()
    }

    /// The value set on `column`, `None` while it is `NotSet`.
    fn set(model: &item::ActiveModel, column: C) -> Option<Value> {
        match model.get(column) {
            ActiveValue::Set(v) => Some(v),
            _ => None,
        }
    }

    fn text(v: &str) -> Option<Value> {
        Some(Value::from(v.to_string()))
    }

    fn unconvertible() -> String {
        t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned()
    }

    fn stored_item() -> item::Model {
        item::Model {
            id: 1,
            secret: "s".into(),
            nick: Some("nick".into()),
            score: Some(3),
            born: None,
            title: "t".into(),
            pass: None,
            avatar: Some("a/old.png".into()),
            addr: None,
        }
    }

    /// What an update takes the place of: a text column it sets to another
    /// value, and nothing else.
    #[test]
    fn only_a_text_column_set_to_another_value_is_replaced() {
        let old = stored_item();
        let mut model = <item::ActiveModel as ActiveModelTrait>::default();
        model.avatar = ActiveValue::Set(Some("a/new.png".into()));
        // Set to what the row holds: nothing is replaced.
        model.title = ActiveValue::Set("t".into());
        // Not a text column.
        model.score = ActiveValue::Set(Some(9));
        // The row held NULL: no file to remove.
        model.pass = ActiveValue::Set(Some("hash".into()));

        assert_eq!(
            replaced_files::<E>(&old, &model),
            [("avatar".to_string(), "a/old.png".to_string())]
        );
    }

    /// A column the write leaves `NotSet` (no right on it, a locked field)
    /// lists nothing: its file is never removed.
    #[test]
    fn a_column_the_write_leaves_alone_is_never_replaced() {
        let old = stored_item();
        let mut model = <item::ActiveModel as ActiveModelTrait>::default();
        model.nick = ActiveValue::Set(Some("other".into()));

        let replaced = replaced_files::<E>(&old, &model);
        assert!(
            !replaced.iter().any(|(name, _)| name == "avatar"),
            "{replaced:?}"
        );
        assert!(
            replaced_files::<E>(&old, &<item::ActiveModel as ActiveModelTrait>::default())
                .is_empty()
        );
    }

    mod moment {
        use sea_orm::entity::prelude::*;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "chg_moments")]
        pub struct Model {
            #[sea_orm(primary_key)]
            pub id: i32,
            pub opens: Time,
            pub seen: DateTime,
            pub sent: DateTimeUtc,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}

        impl ActiveModelBehavior for ActiveModel {}
    }

    /// A row whose three times are `03:04:<second>.<micro>`.
    fn moment_at(second: u32, micro: u32) -> moment::Model {
        let opens = chrono::NaiveTime::from_hms_micro_opt(3, 4, second, micro).unwrap();
        let seen = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap().and_time(opens);
        moment::Model {
            id: 1,
            opens,
            seen,
            sent: seen.and_utc(),
        }
    }

    /// The columns still set once `new`, sent for `names`, met a row holding
    /// `03:04:05.123456`.
    fn still_set(new: moment::Model, names: &[&str]) -> Vec<&'static str> {
        let mut model = moment::ActiveModel {
            id: ActiveValue::NotSet,
            opens: ActiveValue::Set(new.opens),
            seen: ActiveValue::Set(new.seen),
            sent: ActiveValue::Set(new.sent),
        };
        let names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
        keep_fractions::<moment::Entity>(&moment_at(5, 123_456), &mut model, &names);
        <moment::Column as Iterable>::iter()
            .filter(|column| matches!(model.get(*column), ActiveValue::Set(_)))
            .map(|column| column.json_key())
            .collect()
    }

    const TIMES: [&str; 3] = ["opens", "seen", "sent"];

    #[test]
    fn a_time_sent_back_without_its_fraction_leaves_the_column_alone() {
        assert!(still_set(moment_at(5, 0), &TIMES).is_empty());
    }

    #[test]
    fn a_time_really_changed_is_written() {
        assert_eq!(still_set(moment_at(6, 0), &TIMES), TIMES);
        assert_eq!(still_set(moment_at(5, 7), &TIMES), TIMES);
    }

    #[test]
    fn a_time_the_code_set_is_written_even_without_its_fraction() {
        assert_eq!(still_set(moment_at(5, 0), &["seen"]), ["opens", "sent"]);
    }

    #[test]
    fn a_ticked_column_is_set_to_the_value_of_its_field() {
        let form = with(full_form(), &[("title", "Hello"), ("score", "42")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Title), text("Hello"));
        assert_eq!(set(&model, C::Score), Some(Value::Int(Some(42))));
    }

    #[test]
    fn an_integer_field_only_fits_its_column_once_typed() {
        let values: &[(&str, &str)] = &[("score", "0")];
        let mut untyped = Forms::new("");
        untyped.field(&NumericField::integer("score"));
        let untyped = with(untyped, values);
        assert_eq!(
            changes::<E>(
                &untyped,
                &ColumnRights::All,
                RowWrite::Update,
                Secrets::Skip
            )
            .map(|_| ())
            .unwrap_err(),
            vec![("score".to_string(), unconvertible())]
        );

        let mut typed = Forms::new("");
        typed.field(&NumericField::integer("score"));
        super::type_fields::<E>(&mut typed);
        let typed = with(typed, values);
        assert_eq!(
            set(
                &built(&typed, &ColumnRights::All, RowWrite::Update),
                C::Score
            ),
            Some(Value::Int(Some(0)))
        );
    }

    #[test]
    fn a_date_is_read_as_a_date() {
        let form = with(full_form(), &[("born", "2001-02-03")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(
            set(&model, C::Born),
            Some(Value::from(NaiveDate::from_ymd_opt(2001, 2, 3).unwrap()))
        );
    }

    #[test]
    fn a_secret_column_is_never_set_even_with_every_right_and_a_value() {
        let form = with(full_form(), &[("secret", "hunter2"), ("title", "t")]);
        for kind in [RowWrite::Create, RowWrite::Update] {
            let model = built(&form, &ColumnRights::All, kind);
            assert_eq!(set(&model, C::Secret), None);
            assert_eq!(set(&model, C::Title), text("t"));
        }
    }

    #[test]
    fn a_secret_column_is_not_set_when_ticked_either() {
        let rights = only(&[("secret", true, true), ("title", true, true)]);
        let form = with(full_form(), &[("secret", "hunter2"), ("title", "t")]);
        let model = built(&form, &rights, RowWrite::Create);
        assert_eq!(set(&model, C::Secret), None);
        assert_eq!(set(&model, C::Title), text("t"));
    }

    /// A form of the site writes a secret field it declares, on create and on
    /// update alike; the admin's `Skip` above never does.
    #[test]
    fn the_site_writes_a_secret_field_its_form_declares() {
        let form = with(full_form(), &[("secret", "hunter2"), ("title", "t")]);
        for kind in [RowWrite::Create, RowWrite::Update] {
            let model = changes::<E>(&form, &ColumnRights::All, kind, Secrets::Write).unwrap();
            assert_eq!(set(&model, C::Secret), text("hunter2"), "{kind:?}");
            assert_eq!(set(&model, C::Title), text("t"));
        }
    }

    /// Writing secrets lifts no other floor: the key on an update and a
    /// column the form doesn't declare stay `NotSet`.
    #[test]
    fn the_site_writing_secrets_keeps_the_key_and_the_undeclared_columns_out() {
        let mut form = Forms::new("");
        form.field(&NumericField::integer("id"));
        form.field(&TextField::text("title"));
        type_fields(&mut form);
        let form = with(form, &[("id", "7"), ("title", "t")]);
        let model =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Write).unwrap();
        assert_eq!(set(&model, C::Id), None);
        assert_eq!(set(&model, C::Secret), None);
        assert_eq!(set(&model, C::Title), text("t"));
    }

    #[test]
    fn the_key_is_set_on_create_when_the_field_and_the_right_are_there() {
        let form = with(full_form(), &[("id", "7")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Id), Some(Value::Int(Some(7))));
    }

    #[test]
    fn the_key_is_ignored_on_update_even_with_every_right_and_a_value() {
        let form = with(full_form(), &[("id", "7"), ("title", "t")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Id), None);
        assert_eq!(set(&model, C::Title), text("t"));
    }

    #[test]
    fn the_key_on_create_follows_the_create_right() {
        let form = with(full_form(), &[("id", "7")]);
        let denied = only(&[("id", false, true)]);
        assert_eq!(set(&built(&form, &denied, RowWrite::Create), C::Id), None);
        let granted = only(&[("id", true, false)]);
        assert_eq!(
            set(&built(&form, &granted, RowWrite::Create), C::Id),
            Some(Value::Int(Some(7)))
        );
    }

    #[test]
    fn an_empty_key_on_create_is_left_to_the_database() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Id), None);
    }

    #[test]
    fn a_column_ticked_for_create_only_is_set_on_create_and_ignored_on_update() {
        let rights = only(&[("title", true, false)]);
        let form = with(full_form(), &[("title", "t")]);
        assert_eq!(
            set(&built(&form, &rights, RowWrite::Create), C::Title),
            text("t")
        );
        assert_eq!(
            set(&built(&form, &rights, RowWrite::Update), C::Title),
            None
        );
    }

    #[test]
    fn a_column_ticked_for_update_only_is_set_on_update_and_ignored_on_create() {
        let rights = only(&[("title", false, true)]);
        let form = with(full_form(), &[("title", "t")]);
        assert_eq!(
            set(&built(&form, &rights, RowWrite::Create), C::Title),
            None
        );
        assert_eq!(
            set(&built(&form, &rights, RowWrite::Update), C::Title),
            text("t")
        );
    }

    #[test]
    fn only_the_ticked_columns_are_set() {
        let rights = only(&[("title", true, true)]);
        let form = with(
            full_form(),
            &[("title", "t"), ("nick", "n"), ("score", "5")],
        );
        let model = built(&form, &rights, RowWrite::Update);
        assert_eq!(set(&model, C::Title), text("t"));
        assert_eq!(set(&model, C::Nick), None);
        assert_eq!(set(&model, C::Score), None);
    }

    #[test]
    fn no_ticked_column_sets_nothing() {
        let rights = ColumnRights::Only(Vec::new());
        let form = with(full_form(), &[("title", "t")]);
        let model = built(&form, &rights, RowWrite::Create);
        assert_eq!(set(&model, C::Title), None);
    }

    #[test]
    fn a_column_without_a_field_stays_not_set() {
        let mut form = Forms::new("");
        form.field(&TextField::text("title"));
        let form = with(form, &[("title", "t")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Title), text("t"));
        assert_eq!(set(&model, C::Nick), None);
        assert_eq!(set(&model, C::Score), None);
    }

    #[test]
    fn a_readonly_field_is_not_set_even_with_a_value() {
        let mut form = with(full_form(), &[("title", "forged"), ("nick", "n")]);
        form.field_readonly("title", true);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Title), None);
        assert_eq!(set(&model, C::Nick), text("n"));
    }

    #[test]
    fn a_disabled_field_is_not_set_even_with_a_value() {
        let mut form = with(full_form(), &[("title", "forged"), ("nick", "n")]);
        form.field_disabled("title", true);
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Title), None);
        assert_eq!(set(&model, C::Nick), text("n"));
    }

    #[test]
    fn a_field_unlocked_again_is_set() {
        let mut form = with(full_form(), &[("title", "t")]);
        form.field_readonly("title", true);
        form.field_readonly("title", false);
        form.field_disabled("title", true);
        form.field_disabled("title", false);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Title), text("t"));
    }

    #[test]
    fn an_emptied_nullable_text_column_is_set_to_a_typed_null() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Nick), Some(Value::String(None)));
    }

    #[test]
    fn an_emptied_nullable_integer_column_is_set_to_an_integer_null() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Score), Some(Value::Int(None)));
    }

    #[test]
    fn an_emptied_nullable_date_column_is_set_to_a_date_null() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Born), Some(Value::from(None::<NaiveDate>)));
    }

    #[test]
    fn an_emptied_non_nullable_column_stays_not_set() {
        let form = full_form();
        for kind in [RowWrite::Create, RowWrite::Update] {
            let model = built(&form, &ColumnRights::All, kind);
            assert_eq!(set(&model, C::Title), None);
        }
    }

    #[test]
    fn an_empty_password_keeps_the_column_instead_of_clearing_it() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Pass), None);
    }

    #[test]
    fn a_password_not_hashed_yet_is_never_written_in_clear() {
        let form = with(full_form(), &[("pass", "hunter2")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Pass), None);
    }

    #[test]
    fn a_hashed_password_is_written() {
        let form = with(full_form(), &[("pass", "$argon2id$v=19$m=1,t=1,p=1$c$h")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Pass), text("$argon2id$v=19$m=1,t=1,p=1$c$h"));
    }

    // The form registers a `MediaField` wrapped in a `GenericField`: it is that
    // wrapper's answer that counts.
    #[test]
    fn an_empty_file_keeps_the_column_instead_of_clearing_it() {
        let form = full_form();
        let model = built(&form, &ColumnRights::All, RowWrite::Update);
        assert_eq!(set(&model, C::Avatar), None);
    }

    #[test]
    fn a_nullable_column_whose_null_cannot_be_typed_is_an_error() {
        let form = with_addr(full_form());
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).unwrap_err();
        assert_eq!(errors, vec![("addr".to_string(), unconvertible())]);
    }

    /// `form` with an empty `addr`, on a column that can't take a typed NULL.
    fn with_addr(mut form: Forms) -> Forms {
        form.field(&TextField::text("addr"));
        type_fields(&mut form);
        form
    }

    /// A form whose only field is `title`: every other name `add_value`
    /// gives is a value of the code.
    fn title_only(values: &[(&str, &str)]) -> Forms {
        let mut form = Forms::new("");
        form.field(&TextField::text("title"));
        type_fields(&mut form);
        with(form, values)
    }

    #[test]
    fn a_value_of_the_code_is_written_to_its_column_typed_like_it() {
        let form = title_only(&[
            ("title", "t"),
            ("nick", "n"),
            ("score", "42"),
            ("born", "2020-01-02"),
        ]);
        for kind in [RowWrite::Create, RowWrite::Update] {
            for secrets in [Secrets::Skip, Secrets::Write] {
                let model = changes::<E>(&form, &ColumnRights::All, kind, secrets).unwrap();
                assert_eq!(set(&model, C::Title), text("t"));
                assert_eq!(set(&model, C::Nick), text("n"), "{kind:?}");
                assert_eq!(set(&model, C::Score), Some(Value::from(42)));
                assert_eq!(
                    set(&model, C::Born),
                    Some(Value::from(NaiveDate::from_ymd_opt(2020, 1, 2).unwrap()))
                );
                assert_eq!(set(&model, C::Pass), None, "never given: not set");
            }
        }
    }

    #[test]
    fn a_name_of_the_code_that_is_no_column_is_ignored() {
        let form = title_only(&[("title", "t"), ("ghost", "x"), ("Nick", "x")]);
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Title), text("t"));
        assert_eq!(set(&model, C::Nick), None, "names match exactly");
    }

    #[test]
    fn an_unreadable_value_of_the_code_is_an_error_naming_its_column() {
        let form = title_only(&[("score", "abc"), ("born", "2020-13-01")]);
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Write).unwrap_err();
        assert_eq!(
            errors,
            vec![
                ("score".to_string(), unconvertible()),
                ("born".to_string(), unconvertible())
            ]
        );
        let form = title_only(&[("score", "2147483648")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Write).is_err());
        let form = title_only(&[("score", "2147483647")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Write).is_ok());
    }

    #[test]
    fn an_empty_value_of_the_code_is_null_or_leaves_a_required_column() {
        let form = title_only(&[("nick", ""), ("secret", "")]);
        let model =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Write).unwrap();
        assert_eq!(set(&model, C::Nick), Some(Value::String(None)));
        assert_eq!(set(&model, C::Secret), None, "not nullable: left as it is");
        let form = title_only(&[("addr", "")]);
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Write).unwrap_err();
        assert_eq!(errors, vec![("addr".to_string(), unconvertible())]);
    }

    #[test]
    fn a_value_of_the_code_follows_the_floor_like_a_field() {
        let form = title_only(&[("id", "7"), ("secret", "s")]);
        let update =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Write).unwrap();
        assert_eq!(set(&update, C::Id), None, "never the key of an updated row");
        assert_eq!(set(&update, C::Secret), text("s"));
        let create =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Write).unwrap();
        assert_eq!(set(&create, C::Id), Some(Value::from(7)));
        for kind in [RowWrite::Create, RowWrite::Update] {
            let model = built(&form, &ColumnRights::All, kind);
            assert_eq!(
                set(&model, C::Secret),
                None,
                "the admin never writes a secret"
            );
        }
    }

    #[test]
    fn a_value_of_the_code_needs_the_right_on_its_column() {
        let form = title_only(&[("title", "t"), ("nick", "n"), ("score", "1")]);
        let rights = only(&[("title", true, true), ("nick", true, false)]);
        let create = built(&form, &rights, RowWrite::Create);
        assert_eq!(set(&create, C::Nick), text("n"));
        assert_eq!(set(&create, C::Score), None);
        let update = built(&form, &rights, RowWrite::Update);
        assert_eq!(set(&update, C::Nick), None);
        assert_eq!(set(&update, C::Title), text("t"));
    }

    #[test]
    fn a_refused_value_of_the_code_is_no_error() {
        let form = title_only(&[("score", "abc"), ("id", "abc")]);
        let rights = only(&[("title", true, true)]);
        assert!(changes::<E>(&form, &rights, RowWrite::Create, Secrets::Write).is_ok());
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).is_err());
        let form = title_only(&[("id", "abc"), ("secret", "")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).is_ok());
    }

    #[test]
    fn the_request_never_gives_a_value_of_the_code() {
        let mut form = title_only(&[]);
        let sent: crate::utils::aliases::StrMap =
            crate::utils::owned_pairs(&[("title", "t"), ("nick", "forged"), ("id", "9")])
                .into_iter()
                .collect();
        form.fill(&sent, axum::http::Method::POST);
        assert!(form.code_values.is_empty());
        let model = built(&form, &ColumnRights::All, RowWrite::Create);
        assert_eq!(set(&model, C::Title), text("t"));
        assert_eq!(set(&model, C::Nick), None);
        assert_eq!(set(&model, C::Id), None);
    }

    #[test]
    fn a_field_takes_its_value_from_the_code_never_a_copy() {
        let form = title_only(&[("title", "t")]);
        assert!(form.code_values.is_empty());
        let mut form = title_only(&[("nick", "n")]);
        form.clear_values();
        assert!(form.code_values.is_empty());
        assert_eq!(
            set(&built(&form, &ColumnRights::All, RowWrite::Create), C::Nick),
            None
        );
    }

    #[test]
    fn an_unreadable_value_is_an_error_naming_its_field() {
        let form = with(full_form(), &[("score", "abc")]);
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Skip).unwrap_err();
        assert_eq!(errors, vec![("score".to_string(), unconvertible())]);
    }

    #[test]
    fn an_integer_one_above_the_column_width_is_an_error() {
        let form = with(full_form(), &[("score", "2147483647")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Skip).is_ok());
        let form = with(full_form(), &[("score", "2147483648")]);
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Skip).unwrap_err();
        assert_eq!(errors, vec![("score".to_string(), unconvertible())]);
    }

    #[test]
    fn a_value_the_column_cannot_hold_is_an_error() {
        // Untyped: the text field hands a string to an integer column.
        let mut form = Forms::new("");
        form.field(&TextField::text("score"));
        let form = with(form, &[("score", "5")]);
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).unwrap_err();
        assert_eq!(errors, vec![("score".to_string(), unconvertible())]);
    }

    #[test]
    fn every_error_is_reported_not_only_the_first() {
        let form = with_addr(with(
            full_form(),
            &[("score", "abc"), ("born", "not a date")],
        ));
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).unwrap_err();
        assert_eq!(
            errors,
            vec![
                ("score".to_string(), unconvertible()),
                ("born".to_string(), unconvertible()),
                ("addr".to_string(), unconvertible()),
            ]
        );
    }

    #[test]
    fn an_error_on_a_column_not_ticked_is_not_reported() {
        let rights = only(&[("title", true, true)]);
        let form = with(full_form(), &[("score", "abc"), ("title", "t")]);
        let model = built(&form, &rights, RowWrite::Create);
        assert_eq!(set(&model, C::Title), text("t"));
    }

    #[test]
    fn an_error_on_a_locked_field_is_not_reported() {
        let mut form = with(full_form(), &[("score", "abc")]);
        form.field_readonly("score", true);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).is_ok());
    }

    #[test]
    fn an_error_on_a_secret_or_a_key_on_update_is_not_reported() {
        let form = with(full_form(), &[("id", "abc"), ("secret", "x")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).is_ok());
        let errors =
            changes::<E>(&form, &ColumnRights::All, RowWrite::Create, Secrets::Skip).unwrap_err();
        assert_eq!(errors, vec![("id".to_string(), unconvertible())]);
    }

    #[test]
    fn a_valid_form_gives_the_model() {
        let form = with(full_form(), &[("title", "t")]);
        assert!(changes::<E>(&form, &ColumnRights::All, RowWrite::Update, Secrets::Skip).is_ok());
    }

    #[test]
    fn the_write_kind_is_compared_by_value() {
        assert_eq!(RowWrite::Create, RowWrite::Create);
        assert_ne!(RowWrite::Create, RowWrite::Update);
    }
}
