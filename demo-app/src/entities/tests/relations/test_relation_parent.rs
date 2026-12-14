//! Test coverage entity: exercises `has_many`/`has_one`/`many_to_many` in
//! `relations:`, never used by any other real entity in this project.
use runique::prelude::*;

model! {
    TestRelationParent,
    table: "test_relation_parent",
    pk: id => Pk,
    {
        name: text [required],
    },
    relations: {
        has_many: TestRelationChild via parent_id as children,
        has_one: TestRelationProfile via parent_id as profile,
        many_to_many: TestRelationTag through TestRelationParentTag linked tag_id,
    }
}

#[cfg(test)]
mod many_to_many_tests {
    use sea_orm::{Linked, Related};

    use super::super::test_relation_tag;

    /// `L` goes from `TestRelationParent` to `TestRelationTag`.
    fn parent_to_tag<L>(_: L)
    where
        L: Linked<FromEntity = super::Entity, ToEntity = test_relation_tag::Entity>,
    {
    }

    /// `TestRelationParent` reaches `TestRelationTag` with `find_related`.
    fn related_to_tag<E: Related<test_relation_tag::Entity>>() {}

    // The `Linked` is named after its path: the junction, then the column
    // toward the target; it goes from the parent to the tags, in two hops.
    #[test]
    fn the_tags_are_reached_through_the_junction() {
        use super::linked::test_relation_parent_tag::TagId;

        parent_to_tag(TagId);
        assert_eq!(TagId.link().len(), 2);
    }

    // The only relation toward the tags: `find_related` reaches them too,
    // through the same two hops.
    #[test]
    fn the_only_relation_toward_the_tags_is_related() {
        related_to_tag::<super::Entity>();
        let via = <super::Entity as Related<test_relation_tag::Entity>>::via();
        assert!(via.is_some());
    }
}
