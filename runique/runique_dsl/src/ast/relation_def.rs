//! A relation and the actions of its foreign key.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FkAction {
    NoAction,
    Cascade,
    SetNull,
    Restrict,
    SetDefault,
}

pub enum RelationDef {
    /// `belongs_to: Model via column [on_delete, on_update] as "name"`; both
    /// actions default to `NoAction`. `name`: the constraint's in the
    /// database; without it, the name is built from the tables and the column.
    ///
    /// `via (a, b) to (c, d)` joins on several columns: `a` refers to `c` of
    /// `Model`, `b` to `d`. `to` is empty for one column, which refers to the
    /// primary key, and as long as `via` for several.
    BelongsTo {
        model: syn::Ident,
        via: Vec<syn::Ident>,
        to: Vec<syn::Ident>,
        on_delete: FkAction,
        on_update: FkAction,
        name: Option<String>,
    },
    /// `has_many: Model via column as name`: `via` is the column of `Model`
    /// that points back at this model.
    HasMany {
        model: syn::Ident,
        via: syn::Ident,
        as_name: syn::Ident,
    },
    /// `has_one: Model via column as name`: `via` is the column of `Model`
    /// that points back at this model.
    HasOne {
        model: syn::Ident,
        via: syn::Ident,
        as_name: syn::Ident,
    },
    /// `many_to_many: Model through junction [via column] linked column`:
    /// `linked` is the column of `through` that points at `Model`; `via` the
    /// one that points at this model, written only when `through` has more
    /// than one `belongs_to` toward it.
    ManyToMany {
        model: syn::Ident,
        through: syn::Ident,
        via: Option<syn::Ident>,
        linked: syn::Ident,
    },
}

impl RelationDef {
    /// The name of the relation's variant in `Relation`: its column for a
    /// `belongs_to` (`guild_id_user_id` for `via (guild_id, user_id)`), its
    /// `as` for a `has_many` or a `has_one`. Each one of a model has its own.
    /// A `many_to_many` has no variant: it is reached by its `Linked`, named
    /// after its path.
    pub fn name(&self) -> Option<syn::Ident> {
        match self {
            RelationDef::BelongsTo { via, .. } => {
                let joined: Vec<String> = via.iter().map(ToString::to_string).collect();
                let first = via.first()?;
                Some(syn::Ident::new(&joined.join("_"), first.span()))
            }
            RelationDef::HasMany { as_name, .. } | RelationDef::HasOne { as_name, .. } => {
                Some(as_name.clone())
            }
            RelationDef::ManyToMany { .. } => None,
        }
    }
}
