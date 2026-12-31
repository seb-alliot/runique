//! `extend!`: columns added to a table of the framework. A table has one block
//! at most, so each case has its project.
use runique::tokio;

use super::{
    answers::Typed,
    case::{Case, play},
};

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn block_added() {
    play(
        "extend_added",
        &[Case {
            name: "added",
            after: &[
                extension!(
                    "profile",
                    r#"table: "eihwaz_users", enums: { Xrank: [Low, High] }, fields: { bio: textarea [nullable], level: int [default: 1], rank_of: choice [enum(Xrank), default: "Low"], badge: int [required] }"#
                ),
                extension!(
                    "group_note",
                    r#"table: "eihwaz_groups", fields: { note: text [nullable] }"#
                ),
            ],
            filled: &[Typed::Column("eihwaz_users", "badge", "7")],
            changed: &[
                ("SELECT count(bio) + count(level) + count(badge) FROM eihwaz_users", &["0"]),
                ("SELECT count(note) FROM eihwaz_groups", &["0"]),
            ],
            ..Case::EMPTY
        }],
    )
    .await;
}

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn block_changed() {
    play(
        "extend_changed",
        &[Case {
            name: "changed",
            before: &[extension!(
                "profile",
                r#"table: "eihwaz_users", enums: { Xrank: [Low, High] }, fields: { bio: textarea [nullable], phone: phone [nullable], level: int [default: 1], rank_of: choice [enum(Xrank), default: "Low"], gone: int [nullable] }"#
            )],
            after: &[extension!(
                "profile",
                r#"table: "eihwaz_users", enums: { Xrank: [Low, Top [changed_from: "High"], Mid] }, fields: { about: textarea [nullable, changed_from: "bio"], phone: text [nullable, max_length: 40, unique], level: bigint [default: 2], rank_of: choice [enum(Xrank), default: "Top"] }"#
            )],
            destroys: &["eihwaz_users"],
            changed: &[(
                "SELECT count(about) + count(phone) + count(level) FROM eihwaz_users",
                &["0"],
            )],
            refused: &["SELECT gone FROM eihwaz_users"],
            undone: &[(
                "SELECT count(bio) + count(gone) FROM eihwaz_users",
                &["0"],
            )],
            ..Case::EMPTY
        }],
    )
    .await;
}

/// The columns of the block go, the table of the framework stays.
#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn block_removed() {
    play(
        "extend_removed",
        &[Case {
            name: "removed",
            before: &[extension!(
                "profile",
                r#"table: "eihwaz_users", enums: { Xrank: [Low, High] }, fields: { bio: textarea [nullable], rank_of: choice [enum(Xrank), default: "Low"] }"#
            )],
            destroys: &["eihwaz_users"],
            changed: &[("SELECT count(username) FROM eihwaz_users", &["0"])],
            refused: &["SELECT bio FROM eihwaz_users"],
            undone: &[("SELECT count(bio) FROM eihwaz_users", &["0"])],
            ..Case::EMPTY
        }],
    )
    .await;
}
