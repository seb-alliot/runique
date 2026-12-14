//! The `many_to_many` between `TestRelationParent` and `TestRelationTag`,
//! through the junction `TestRelationParentTag`: what the database gives back
//! through each `Linked` and through `Related`, both ways. Each test prints
//! what it tried and what came back, so the output reads like a log of the
//! run.
use runique::{
    prelude::*,
    runique_test::{TestFailure, runique_test},
};
use sea_orm::{DbErr, ModelTrait};

use crate::entities::{
    test_relation_parent as parent, test_relation_parent_tag as junction,
    test_relation_tag as tag,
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
