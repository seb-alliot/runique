//! The `many_to_many` between `TestRelationParent` and `TestRelationTag`,
//! through the junction `TestRelationParentTag`: what the database gives back
//! through each `Linked` and through `Related`, both ways. Then the
//! `many_to_many` of `TestRelationPerson` toward itself, through
//! `TestRelationFollow`, where `via` picks the column back to the person.
//! Then the `belongs_to` and `has_many` of `TestRelationCategory` toward
//! itself, through their `Linked`. Each test prints what it tried and what came back, so the output reads
//! like a log of the run.
use runique::{
    prelude::*,
    runique_test::{TestFailure, runique_test},
};
use sea_orm::{DbErr, ModelTrait};

use crate::entities::{
    test_relation_category as category, test_relation_follow as follow,
    test_relation_parent as parent, test_relation_parent_tag as junction,
    test_relation_person as person, test_relation_tag as tag,
};

/// The rows a test builds: two parents, three tags, and the links
/// `first` ↔ `red`, `first` ↔ `blue`, `second` ↔ `blue`; `green` has none.
struct Rows {
    first: parent::Model,
    second: parent::Model,
    red: tag::Model,
    blue: tag::Model,
    green: tag::Model,
}

async fn new_parent(db: &ADb, name: &str) -> Result<parent::Model, DbErr> {
    parent::ActiveModel {
        name: Set(name.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn new_tag(db: &ADb, name: &str) -> Result<tag::Model, DbErr> {
    tag::ActiveModel {
        name: Set(name.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn link(db: &ADb, parent: &parent::Model, tag: &tag::Model) -> Result<(), DbErr> {
    junction::ActiveModel {
        parent_id: Set(parent.id),
        tag_id: Set(tag.id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    eprintln!("    data: {} ↔ {}", parent.name, tag.name);
    Ok(())
}

async fn rows(db: &ADb) -> Result<Rows, DbErr> {
    let rows = Rows {
        first: new_parent(db, "runique_test parent first").await?,
        second: new_parent(db, "runique_test parent second").await?,
        red: new_tag(db, "runique_test tag red").await?,
        blue: new_tag(db, "runique_test tag blue").await?,
        green: new_tag(db, "runique_test tag green").await?,
    };
    link(db, &rows.first, &rows.red).await?;
    link(db, &rows.first, &rows.blue).await?;
    link(db, &rows.second, &rows.blue).await?;
    Ok(rows)
}

/// The names of `models`, sorted: the order the database returns them in
/// isn't part of what is checked.
fn names<M>(models: &[M], name: fn(&M) -> &str) -> Vec<String> {
    let mut names: Vec<String> = models.iter().map(|m| name(m).to_string()).collect();
    names.sort();
    names
}

fn tag_name(model: &tag::Model) -> &str {
    &model.name
}

fn parent_name(model: &parent::Model) -> &str {
    &model.name
}

/// `Err` naming `what` when `got` isn't `expected`.
fn same(what: &str, got: Vec<String>, expected: &[&String]) -> Result<(), DbErr> {
    let mut expected: Vec<String> = expected.iter().map(|e| e.to_string()).collect();
    expected.sort();
    if got != expected {
        return Err(DbErr::Custom(format!(
            "{what}: got {got:?}, expected {expected:?}"
        )));
    }
    eprintln!("    ✓ {what}: {got:?}");
    Ok(())
}

// From a parent, its tags through the junction: by its `Linked`, named
// after the path, and by `Related`, the only relation toward the tags.
#[tokio::test]
async fn a_parent_reaches_its_tags_through_the_junction() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = rows(db).await?;
        let linked = rows
            .first
            .find_linked(parent::linked::test_relation_parent_tag::TagId)
            .all(db)
            .await?;
        same(
            "first, find_linked",
            names(&linked, tag_name),
            &[&rows.red.name, &rows.blue.name],
        )?;

        let related = rows.first.find_related(tag::Entity).all(db).await?;
        same(
            "first, find_related",
            names(&related, tag_name),
            &[&rows.red.name, &rows.blue.name],
        )?;

        let linked = rows
            .second
            .find_linked(parent::linked::test_relation_parent_tag::TagId)
            .all(db)
            .await?;
        same(
            "second, find_linked",
            names(&linked, tag_name),
            &[&rows.blue.name],
        )?;
        Ok(())
    })
    .await
}

// From a tag, its parents: the same junction, read the other way.
#[tokio::test]
async fn a_tag_reaches_its_parents_through_the_junction() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = rows(db).await?;
        let linked = rows
            .blue
            .find_linked(tag::linked::test_relation_parent_tag::ParentId)
            .all(db)
            .await?;
        same(
            "blue, find_linked",
            names(&linked, parent_name),
            &[&rows.first.name, &rows.second.name],
        )?;

        let related = rows.blue.find_related(parent::Entity).all(db).await?;
        same(
            "blue, find_related",
            names(&related, parent_name),
            &[&rows.first.name, &rows.second.name],
        )?;

        let linked = rows
            .red
            .find_linked(tag::linked::test_relation_parent_tag::ParentId)
            .all(db)
            .await?;
        same(
            "red, find_linked",
            names(&linked, parent_name),
            &[&rows.first.name],
        )?;
        Ok(())
    })
    .await
}

// A tag no parent is linked to reaches nothing.
#[tokio::test]
async fn a_tag_without_link_reaches_no_parent() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = rows(db).await?;

        let linked = rows
            .green
            .find_linked(tag::linked::test_relation_parent_tag::ParentId)
            .all(db)
            .await?;
        same(
            "green, find_linked",
            names(&linked, parent_name),
            &[],
        )?;
        Ok(())
    })
    .await
}

/// The rows of the self `many_to_many`: `ann` follows `bob` and `cid`,
/// `bob` follows `ann` and `cid`, `cid` follows no one.
struct People {
    ann: person::Model,
    bob: person::Model,
    cid: person::Model,
}

async fn new_person(db: &ADb, name: &str) -> Result<person::Model, DbErr> {
    person::ActiveModel {
        name: Set(name.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn follows(
    db: &ADb,
    follower: &person::Model,
    followed: &person::Model,
) -> Result<(), DbErr> {
    follow::ActiveModel {
        follower_id: Set(follower.id),
        followed_id: Set(followed.id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    eprintln!("    data: {} → {}", follower.name, followed.name);
    Ok(())
}

async fn people(db: &ADb) -> Result<People, DbErr> {
    let people = People {
        ann: new_person(db, "runique_test person ann").await?,
        bob: new_person(db, "runique_test person bob").await?,
        cid: new_person(db, "runique_test person cid").await?,
    };
    follows(db, &people.ann, &people.bob).await?;
    follows(db, &people.ann, &people.cid).await?;
    follows(db, &people.bob, &people.ann).await?;
    follows(db, &people.bob, &people.cid).await?;
    Ok(people)
}

fn person_name(model: &person::Model) -> &str {
    &model.name
}

// From a person, the people it follows: the junction is entered by
// `follower_id` (`via`) and left by `followed_id` (`linked`). Read the other
// way, `cid` would reach `ann` and `bob`: it reaches no one. No
// `find_related` here: a relation toward the model itself has no `Related`.
#[tokio::test]
async fn a_person_reaches_the_people_it_follows() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let people = people(db).await?;
        let linked = people
            .ann
            .find_linked(person::linked::test_relation_follow::follower_id::FollowedId)
            .all(db)
            .await?;
        same(
            "ann, find_linked",
            names(&linked, person_name),
            &[&people.bob.name, &people.cid.name],
        )?;

        let linked = people
            .bob
            .find_linked(person::linked::test_relation_follow::follower_id::FollowedId)
            .all(db)
            .await?;
        same(
            "bob, find_linked",
            names(&linked, person_name),
            &[&people.ann.name, &people.cid.name],
        )?;

        let linked = people
            .cid
            .find_linked(person::linked::test_relation_follow::follower_id::FollowedId)
            .all(db)
            .await?;
        same("cid, find_linked", names(&linked, person_name), &[])?;
        Ok(())
    })
    .await
}

/// The rows of the relations toward the model itself: `root` has the
/// children `left` and `right`; `left` has the child `leaf`.
struct Categories {
    root: category::Model,
    left: category::Model,
    right: category::Model,
    leaf: category::Model,
}

async fn new_category(
    db: &ADb,
    name: &str,
    parent: Option<&category::Model>,
) -> Result<category::Model, DbErr> {
    let category = category::ActiveModel {
        name: Set(name.to_string()),
        parent_id: Set(parent.map(|p| p.id)),
        ..Default::default()
    }
    .insert(db)
    .await?;
    if let Some(parent) = parent {
        eprintln!("    data: {} → parent {}", category.name, parent.name);
    }
    Ok(category)
}

async fn categories(db: &ADb) -> Result<Categories, DbErr> {
    let root = new_category(db, "runique_test category root", None).await?;
    let left = new_category(db, "runique_test category left", Some(&root)).await?;
    let right = new_category(db, "runique_test category right", Some(&root)).await?;
    let leaf = new_category(db, "runique_test category leaf", Some(&left)).await?;
    Ok(Categories {
        root,
        left,
        right,
        leaf,
    })
}

fn category_name(model: &category::Model) -> &str {
    &model.name
}

// From a category, its parent by the `Linked` of the `belongs_to`; the root
// has none.
#[tokio::test]
async fn a_category_reaches_its_parent() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = categories(db).await?;
        let linked = rows
            .leaf
            .find_linked(category::linked::ParentId)
            .all(db)
            .await?;
        same(
            "leaf, parent",
            names(&linked, category_name),
            &[&rows.left.name],
        )?;

        let linked = rows
            .root
            .find_linked(category::linked::ParentId)
            .all(db)
            .await?;
        same("root, parent", names(&linked, category_name), &[])?;
        Ok(())
    })
    .await
}

// From a category, its children by the `Linked` of the `has_many`: only
// the direct ones, not the children of its children.
#[tokio::test]
async fn a_category_reaches_its_children() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = categories(db).await?;
        let linked = rows
            .root
            .find_linked(category::linked::Children)
            .all(db)
            .await?;
        same(
            "root, children",
            names(&linked, category_name),
            &[&rows.left.name, &rows.right.name],
        )?;

        let linked = rows
            .leaf
            .find_linked(category::linked::Children)
            .all(db)
            .await?;
        same("leaf, children", names(&linked, category_name), &[])?;
        Ok(())
    })
    .await
}

// Every category with its parent, in one query: `find_also_linked` joins
// the same table under an alias.
#[tokio::test]
async fn categories_are_listed_with_their_parent() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let rows = categories(db).await?;
        let pairs = category::Entity::find()
            .filter(category::Column::Name.starts_with("runique_test category"))
            .find_also_linked(category::linked::ParentId)
            .all(db)
            .await?;
        let mut got: Vec<String> = pairs
            .iter()
            .map(|(child, parent)| {
                let parent = parent.as_ref().map_or("-", |p| p.name.as_str());
                format!("{} / {}", child.name, parent)
            })
            .collect();
        got.sort();
        let expected = [
            format!("{} / {}", rows.leaf.name, rows.left.name),
            format!("{} / {}", rows.left.name, rows.root.name),
            format!("{} / {}", rows.right.name, rows.root.name),
            format!("{} / -", rows.root.name),
        ];
        same(
            "every category / its parent",
            got,
            &expected.iter().collect::<Vec<_>>(),
        )?;
        Ok(())
    })
    .await
}
