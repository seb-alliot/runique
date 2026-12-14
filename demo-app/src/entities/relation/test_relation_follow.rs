//! Test coverage entity: the junction of the `many_to_many` that
//! `TestRelationPerson` declares toward itself. Both columns lead to
//! `TestRelationPerson`: `follower_id` is the one who follows,
//! `followed_id` the one followed.
use runique::prelude::*;

model! {
    TestRelationFollow,
    table: "test_relation_follow",
    pk: id => Pk,
    {
        follower_id: Pk [required],
        followed_id: Pk [required],
    },
    relations: {
        belongs_to: TestRelationPerson via follower_id [cascade],
        belongs_to: TestRelationPerson via followed_id [cascade],
    },
    meta: {
        unique_together: [(follower_id, followed_id)],
    }
}
