//! Test coverage entity: a `many_to_many` toward itself. The junction
//! `TestRelationFollow` has two `belongs_to` toward this model, so `via`
//! names the column that leads back here.
use runique::prelude::*;

model! {
    TestRelationPerson,
    table: "test_relation_person",
    pk: id => Pk,
    {
        name: text [required],
    },
    relations: {
        many_to_many: TestRelationPerson through TestRelationFollow via follower_id linked followed_id,
    }
}
