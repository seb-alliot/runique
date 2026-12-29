use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use super::*;
use crate::translation::Lang;

#[tokio::test]
async fn the_work_leaves_the_server_thread_and_keeps_the_language() {
    let server = std::thread::current().id();
    for lang in [Lang::Fr, Lang::De] {
        let (thread, seen) = with_lang(
            lang,
            on_blocking_thread(|| (std::thread::current().id(), current_lang())),
        )
        .await;
        assert_ne!(thread, server);
        assert_eq!(seen, lang);
    }
}

#[tokio::test]
async fn a_work_that_panics_panics_in_the_request_and_gives_its_slot_back() {
    let failing = tokio::spawn(on_blocking_thread(|| -> () { panic!("bad hasher") }));
    let error = failing.await.unwrap_err();
    assert_eq!(
        error.into_panic().downcast_ref::<&str>(),
        Some(&"bad hasher")
    );
    let cores = std::thread::available_parallelism().unwrap().get();
    for _ in 0..=cores {
        assert_eq!(on_blocking_thread(|| 1).await, 1);
    }
}

#[tokio::test]
async fn no_more_works_at_once_than_cores() {
    let cores = std::thread::available_parallelism().unwrap().get();
    let (running, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let works = (0..cores * 3).map(|_| {
        let (running, most) = (Arc::clone(&running), Arc::clone(&most));
        tokio::spawn(on_blocking_thread(move || {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(20));
            running.fetch_sub(1, Ordering::SeqCst);
        }))
    });
    for work in works.collect::<Vec<_>>() {
        work.await.unwrap();
    }
    let most = most.load(Ordering::SeqCst);
    assert!((1..=cores).contains(&most), "{most} at once, {cores} cores");
}
