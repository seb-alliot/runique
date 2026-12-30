use sea_orm::DbErr;

use super::linked_delete_error;
use crate::{db::error::is_foreign_key_violation, forms::data::save::WriteError};

#[test]
fn the_three_engines_are_recognised_and_a_unique_violation_is_not() {
    let blocked = [
        "FOREIGN KEY constraint failed",
        "update or delete on table \"posts\" violates foreign key constraint \"comments_post_id_posts_fkey\"",
        "Cannot delete or update a parent row: a foreign key constraint fails (`demo`.`comments`, CONSTRAINT `comments_post_id_posts_fkey` FOREIGN KEY (`post_id`) REFERENCES `posts` (`id`))",
    ];
    for sample in blocked {
        let err = DbErr::Custom(sample.to_string());
        assert!(is_foreign_key_violation(&err), "{sample}");
        let shown = linked_delete_error(err.into()).to_string();
        assert!(
            !shown.to_ascii_lowercase().contains("foreign key"),
            "{shown}"
        );
        assert!(!shown.contains("posts"), "{shown}");
        assert!(!shown.contains("comments"), "{shown}");
    }
    let unique = DbErr::Custom(
        "duplicate key value violates unique constraint \"users_email_key\"".to_string(),
    );
    assert!(!is_foreign_key_violation(&unique));
    assert!(
        matches!(linked_delete_error(unique.into()), WriteError::Db(kept) if kept.to_string().contains("unique"))
    );
}
