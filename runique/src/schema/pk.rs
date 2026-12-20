//! User primary key type: `i32` by default, `i64` with `big-pk`, `Uuid` (v7) with `pk-uuid`,
//! `String` with `pk-string`.

#[cfg(any(
    all(feature = "big-pk", feature = "pk-uuid"),
    all(feature = "big-pk", feature = "pk-string"),
    all(feature = "pk-uuid", feature = "pk-string")
))]
compile_error!(
    "features `big-pk`, `pk-uuid` and `pk-string` are mutually exclusive — enable at most one of them"
);

/// User primary key type.
///
/// Defaults to `i32`. Enable `big-pk` to switch to `i64`, `pk-uuid` to switch to
/// `uuid::Uuid` (generated as UUIDv7: time-ordered, avoids B-tree index fragmentation),
/// or `pk-string` to switch to `String` (the text of a UUIDv7 when the row
/// doesn't set its own):
///
/// ```toml
/// runique = { version = "...", features = ["big-pk"] }       # i64
/// runique = { version = "...", features = ["pk-uuid"] }      # Uuid
/// runique = { version = "...", features = ["pk-string"] }    # String
/// ```
#[cfg(feature = "pk-uuid")]
pub type Pk = uuid::Uuid;

#[cfg(all(feature = "pk-string", not(feature = "pk-uuid")))]
pub type Pk = String;

#[cfg(all(
    feature = "big-pk",
    not(any(feature = "pk-uuid", feature = "pk-string"))
))]
pub type Pk = i64;

#[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
pub type Pk = i32;

/// The value behind `id`. The one place that knows whether [`Pk`] is `Copy`:
/// a `String` is cloned, an integer or a `Uuid` copied.
#[cfg(feature = "pk-string")]
pub(crate) fn copy_pk(id: &Pk) -> Pk {
    id.clone()
}

/// The value behind `id`. The one place that knows whether [`Pk`] is `Copy`:
/// a `String` is cloned, an integer or a `Uuid` copied.
#[cfg(not(feature = "pk-string"))]
pub(crate) fn copy_pk(id: &Pk) -> Pk {
    *id
}
