//! Test coverage entity: a `belongs_to` and a `has_many` toward the model
//! itself, a category and its parent. Neither gets `Related`; each gets a
//! `Linked` named after its variant: `linked::ParentId`, `linked::Children`.
use runique::prelude::*;

model! {
    TestRelationCategory,
    table: "test_relation_category",
    pk: id => Pk,
    {
        name:      text [required],
        parent_id: Pk [nullable],
    },
    relations: {
        belongs_to: TestRelationCategory via parent_id [cascade],
        has_many: TestRelationCategory via parent_id as children,
    }
}
