use tower_sessions::{
    SessionStore,
    cookie::time::{Duration, OffsetDateTime},
    session::{Id, Record},
};

use super::*;
use crate::auth::{
    constants::SESSION_USER_ID_KEY, gate::test_support::fixtures::pk,
    session::store::CleaningMemoryStore,
};

/// A session that lives another hour, signed in as `user` when given.
fn session(user: Option<Pk>) -> Record {
    let mut record = Record {
        id: Id::default(),
        data: Default::default(),
        expiry_date: OffsetDateTime::now_utc() + Duration::hours(1),
    };
    if let Some(id) = user {
        record
            .data
            .insert(SESSION_USER_ID_KEY.to_string(), serde_json::json!(id));
    }
    record
}

async fn engine_with(memory: Option<Arc<CleaningMemoryStore>>) -> RuniqueEngine {
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let mut engine = RuniqueEngine::new(RuniqueConfig::default(), Tera::default(), db);
    engine.sessions.memory = memory;
    engine
}

#[tokio::test]
async fn forgetting_a_user_drops_their_sessions_from_memory_and_nobody_elses() {
    let store = Arc::new(CleaningMemoryStore::default());
    let mut first = session(Some(pk(42)));
    let mut second = session(Some(pk(42)));
    let mut other = session(Some(pk(7)));
    let mut anonymous = session(None);
    for record in [&mut first, &mut second, &mut other, &mut anonymous] {
        store.create(record).await.unwrap();
    }
    let engine = engine_with(Some(store.clone())).await;

    engine.forget_user_sessions(pk(42)).await;

    assert!(store.load(&first.id).await.unwrap().is_none());
    assert!(store.load(&second.id).await.unwrap().is_none());
    assert!(store.load(&other.id).await.unwrap().is_some());
    assert!(store.load(&anonymous.id).await.unwrap().is_some());
}

// A session store plugged in by the application: Runique holds no copy.
#[tokio::test]
async fn without_a_memory_store_there_is_nothing_to_forget() {
    engine_with(None).await.forget_user_sessions(pk(42)).await;
}
