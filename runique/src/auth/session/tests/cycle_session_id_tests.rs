use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use async_trait::async_trait;
use tower_sessions::{
    Session, SessionStore,
    session::{Id, Record},
    session_store,
};
use tracing_test::traced_test;

use super::cycle_session_id;

/// A store that refuses to forget an id, `refusals` times.
#[derive(Debug)]
struct Refusing {
    refusals: AtomicUsize,
}

#[async_trait]
impl SessionStore for Refusing {
    async fn save(&self, _record: &Record) -> session_store::Result<()> {
        Ok(())
    }

    async fn load(&self, _id: &Id) -> session_store::Result<Option<Record>> {
        Ok(None)
    }

    async fn delete(&self, _id: &Id) -> session_store::Result<()> {
        let left = self.refusals.load(Ordering::SeqCst);
        if left == 0 {
            return Ok(());
        }
        self.refusals.store(left - 1, Ordering::SeqCst);
        Err(session_store::Error::Backend("refused".into()))
    }
}

fn session(refusals: usize) -> Session {
    let store = Refusing {
        refusals: AtomicUsize::new(refusals),
    };
    Session::new(None, Arc::new(store), None)
}

/// How many lines of the journal tell a failed renewal.
fn renewals_logged(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|line| line.contains("cycle session id"))
        .count()
}

#[traced_test]
#[tokio::test]
async fn one_refusal_is_logged_once_and_the_id_is_renewed() {
    assert!(cycle_session_id(&session(1)).await.is_ok());
    logs_assert(|lines: &[&str]| match renewals_logged(lines) {
        1 => Ok(()),
        n => Err(format!("{n} lines")),
    });
}

#[traced_test]
#[tokio::test]
async fn two_refusals_are_logged_twice_and_the_failure_is_given_back() {
    assert!(cycle_session_id(&session(2)).await.is_err());
    logs_assert(|lines: &[&str]| match renewals_logged(lines) {
        2 => Ok(()),
        n => Err(format!("{n} lines")),
    });
}
