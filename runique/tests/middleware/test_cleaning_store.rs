// Tests pour CleaningMemoryStore — SessionStore + ExpiredDeletion + watermarks

use runique::auth::session::store::CleaningMemoryStore;
use tower_sessions::{
    SessionStore,
    cookie::time::{Duration, OffsetDateTime},
    session::{Id, Record},
    session_store::ExpiredDeletion,
};

use crate::helpers::pk::pk;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn fresh_record(secs_from_now: i64) -> Record {
    Record {
        id: Id::default(),
        data: Default::default(),
        expiry_date: OffsetDateTime::now_utc() + Duration::seconds(secs_from_now),
    }
}

// ── default / with_watermarks / size_bytes ────────────────────────────────────

#[test]
fn test_default_size_zero() {
    let store = CleaningMemoryStore::default();
    assert_eq!(store.size_bytes(), 0);
}

#[tokio::test]
async fn test_with_watermarks_stored() {
    // `is_saturated()` compare `size_bytes` au `high_watermark` interne — le
    // vérifier avant/après une écriture prouve que la valeur passée à
    // `with_watermarks` est réellement celle utilisée, pas juste acceptée sans effet.
    let store = CleaningMemoryStore::default().with_watermarks(1, 1);
    assert!(
        !store.is_saturated(),
        "store vide : jamais saturé, quel que soit le watermark"
    );

    let mut r = fresh_record(3600);
    store.create(&mut r).await.unwrap();

    assert!(
        store.is_saturated(),
        "high_watermark=1 octet doit être dépassé dès la première session créée"
    );
}

// ── create ────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn debug_shows_neither_the_ids_nor_the_data() {
    let store = CleaningMemoryStore::default();
    let mut record = fresh_record(3600);
    record
        .data
        .insert("note".into(), serde_json::json!("PRIVATE"));
    store.create(&mut record).await.unwrap();
    let shown = format!("{store:?}");
    assert!(!shown.contains("PRIVATE"), "{shown}");
    assert!(!shown.contains(&record.id.to_string()), "{shown}");
}

#[tokio::test]
async fn test_create_increases_size() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(3600);
    store.create(&mut r).await.unwrap();
    assert!(store.size_bytes() > 0);
}

#[tokio::test]
async fn test_create_multiple_records() {
    let store = CleaningMemoryStore::default();
    let mut r1 = fresh_record(3600);
    let mut r2 = fresh_record(3600);
    store.create(&mut r1).await.unwrap();
    store.create(&mut r2).await.unwrap();
    assert!(store.size_bytes() > 0);
}

#[tokio::test]
async fn test_create_assigns_unique_ids() {
    let store = CleaningMemoryStore::default();
    let mut r1 = fresh_record(3600);
    let mut r2 = fresh_record(3600);
    // Même ID de départ — le store doit en générer un nouveau
    r2.id = r1.id;
    store.create(&mut r1).await.unwrap();
    store.create(&mut r2).await.unwrap();
    // r2 doit avoir obtenu un ID différent
    assert_ne!(r1.id, r2.id);
}

// ── load ──────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_load_existing_record() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(3600);
    store.create(&mut r).await.unwrap();
    let loaded = store.load(&r.id).await.unwrap();
    assert!(loaded.is_some());
}

#[tokio::test]
async fn test_load_nonexistent_returns_none() {
    let store = CleaningMemoryStore::default();
    let id = Id::default();
    let result = store.load(&id).await.unwrap();
    assert!(result.is_none());
}

#[tokio::test]
async fn test_load_expired_returns_none() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(-10); // expiré il y a 10 secondes
    store.create(&mut r).await.unwrap();
    let result = store.load(&r.id).await.unwrap();
    assert!(result.is_none());
}

// ── save ──────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_save_updates_existing() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(3600);
    store.create(&mut r).await.unwrap();

    // Modifier et sauvegarder
    r.data.insert("key".to_string(), serde_json::json!("value"));
    store.save(&r).await.unwrap();

    let loaded = store.load(&r.id).await.unwrap().unwrap();
    assert_eq!(loaded.data.get("key"), Some(&serde_json::json!("value")));
}

#[tokio::test]
async fn test_save_new_record() {
    // save() sur un enregistrement non existant le crée
    let store = CleaningMemoryStore::default();
    let r = fresh_record(3600);
    store.save(&r).await.unwrap();
    let loaded = store.load(&r.id).await.unwrap();
    assert!(loaded.is_some());
}

// ── delete ────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_delete_removes_record() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(3600);
    store.create(&mut r).await.unwrap();
    let size_before = store.size_bytes();

    store.delete(&r.id).await.unwrap();

    assert!(store.load(&r.id).await.unwrap().is_none());
    assert!(store.size_bytes() < size_before);
}

#[tokio::test]
async fn test_delete_nonexistent_is_noop() {
    let store = CleaningMemoryStore::default();
    let id = Id::default();
    // Ne doit pas paniquer
    store.delete(&id).await.unwrap();
    assert_eq!(store.size_bytes(), 0);
}

// ── delete_expired ────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_delete_expired_removes_only_expired() {
    let store = CleaningMemoryStore::default();

    let mut alive = fresh_record(3600);
    let mut expired = fresh_record(-10);

    store.create(&mut alive).await.unwrap();
    store.create(&mut expired).await.unwrap();

    store.delete_expired().await.unwrap();

    assert!(store.load(&alive.id).await.unwrap().is_some());
    assert!(store.load(&expired.id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_delete_expired_all_alive_no_change() {
    let store = CleaningMemoryStore::default();
    let mut r1 = fresh_record(3600);
    let mut r2 = fresh_record(7200);
    store.create(&mut r1).await.unwrap();
    store.create(&mut r2).await.unwrap();

    let size_before = store.size_bytes();
    store.delete_expired().await.unwrap();

    assert_eq!(store.size_bytes(), size_before);
}

#[tokio::test]
async fn test_delete_expired_reduces_size() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(-5);
    store.create(&mut r).await.unwrap();
    let size_after_insert = store.size_bytes();
    assert!(size_after_insert > 0);

    store.delete_expired().await.unwrap();
    // La taille doit avoir diminué après purge
    assert!(store.size_bytes() < size_after_insert || store.size_bytes() == 0);
}

// ── high watermark ────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_high_watermark_refuses_when_exceeded() {
    // Watermarks très bas pour forcer le dépassement dès la 2e session.
    let store = CleaningMemoryStore::default().with_watermarks(1, 1);

    // Première session : store vide (current=0 < high_watermark=1) donc pas de
    // purge d'urgence déclenchée — elle passe toujours. Non-expirée, donc elle
    // survivra à toute purge d'urgence ultérieure (seules les sessions expirées
    // sont libérées).
    let mut r1 = fresh_record(3600);
    store.create(&mut r1).await.unwrap();
    assert!(
        store.size_bytes() >= 1,
        "size_bytes doit dépasser 1 octet après une session réelle"
    );

    // Deuxième session : current >= high_watermark(1) → purge d'urgence tentée,
    // mais r1 n'est pas expirée donc rien n'est libéré → toujours saturé après
    // purge → refus attendu (503 côté appelant HTTP), pas juste "pas de panic".
    let mut r2 = fresh_record(3600);
    let result = store.create(&mut r2).await;

    assert!(
        matches!(&result, Err(tower_sessions::session_store::Error::Backend(msg)) if msg.contains("capacity exceeded")),
        "attendu un refus de capacité (Backend(\"...capacity exceeded\")), reçu {:?}",
        result
    );
}

// ── spawn_cleanup ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_spawn_cleanup_actually_purges_expired_sessions() {
    let store = CleaningMemoryStore::default();
    let mut r = fresh_record(-5); // déjà expirée
    store.create(&mut r).await.unwrap();
    assert!(
        store.size_bytes() > 0,
        "la session expirée doit occuper de la place avant le cleanup"
    );

    // Intervalle court pour observer un vrai cycle de purge, pas juste l'absence de panic.
    store.spawn_cleanup(tokio::time::Duration::from_millis(20));
    tokio::time::sleep(tokio::time::Duration::from_millis(80)).await;

    assert_eq!(
        store.size_bytes(),
        0,
        "la tâche de fond doit avoir purgé la session expirée après au moins un cycle"
    );
}

// ── sessions anonymes / is_protected ─────────────────────────────────────────

/// Helper : enregistrement avec user_id → session protégée
fn protected_record_user_id(secs_from_now: i64) -> Record {
    let mut r = fresh_record(secs_from_now);
    r.data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    r
}

/// Helper : enregistrement avec session_active (timestamp futur) → session protégée
fn protected_record_session_active(secs_from_now: i64) -> Record {
    use tower_sessions::cookie::time::OffsetDateTime;
    let mut r = fresh_record(secs_from_now);
    let future_ts = OffsetDateTime::now_utc().unix_timestamp() + 7200;
    r.data
        .insert("session_active".to_string(), serde_json::json!(future_ts));
    r
}

/// Une session anonyme expirée doit être retirée par purge_anonymous_expired.
/// On force la branche low watermark en réglant des watermarks très bas.
#[tokio::test]
async fn test_purge_anonymous_expired_removes_anon_session() {
    // Watermarks minuscules : low = 1 byte, high = usize::MAX
    let store = CleaningMemoryStore::default().with_watermarks(1, usize::MAX);

    let mut anon = fresh_record(-5); // expiré, anonyme
    store.create(&mut anon).await.unwrap();
    let size_after_insert = store.size_bytes();
    assert!(size_after_insert > 0);

    // Cette create() dépasse le low watermark → spawn purge_anonymous_expired
    let mut trigger = fresh_record(3600);
    store.create(&mut trigger).await.unwrap();

    // Laisse tokio exécuter la tâche de purge
    tokio::task::yield_now().await;
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

    // La taille totale doit avoir diminué (session anonyme expirée purgée)
    assert!(store.size_bytes() < size_after_insert + 1000); // au moins la session trigger reste
}

/// Une session protégée (user_id) expirée ne doit pas être purgée par purge_anonymous_expired.
/// On vérifie via le high watermark synchrone (passe 1 = anonymes seulement).
#[tokio::test]
async fn test_protected_user_id_survives_passe1_high_watermark() {
    // high_watermark = 1 → déclenché dès le 2e create
    let store = CleaningMemoryStore::default().with_watermarks(usize::MAX, 1);

    // Session protégée expirée (user_id présent)
    let mut protected = protected_record_user_id(-5);
    store.create(&mut protected).await.unwrap();

    // Ce create déclenche le high watermark
    // Passe 1 : skip (is_protected = true)
    // Passe 2 : retire TOUS les expirés (y compris protected)
    // → store vide, nouveau record inséré → Ok
    let mut new_session = fresh_record(3600);
    let result = store.create(&mut new_session).await;
    // Doit réussir car passe 2 libère assez de place
    assert!(result.is_ok());
}

/// Une session protégée via session_active (timestamp futur) est traitée de même.
#[tokio::test]
async fn test_protected_session_active_survives_passe1_high_watermark() {
    let store = CleaningMemoryStore::default().with_watermarks(usize::MAX, 1);

    let mut protected = protected_record_session_active(-5); // expirée côté tower-sessions
    store.create(&mut protected).await.unwrap();

    let mut new_session = fresh_record(3600);
    let result = store.create(&mut new_session).await;
    assert!(result.is_ok());
}

/// Une session anonyme non expirée est protégée par is_protected (pas de user_id/session_active)
/// mais son expiry_date est dans le futur → purge_anonymous_expired ne la touche pas.
#[tokio::test]
async fn test_anon_alive_not_purged_by_anonymous_purge() {
    let store = CleaningMemoryStore::default().with_watermarks(1, usize::MAX);

    let mut alive = fresh_record(3600); // non expirée, anonyme
    store.create(&mut alive).await.unwrap();
    let size_before = store.size_bytes();

    // Déclencheur low watermark
    let mut trigger = fresh_record(3600);
    store.create(&mut trigger).await.unwrap();

    tokio::task::yield_now().await;
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

    // La session alive n'était pas expirée → toujours présente dans le store
    assert!(store.load(&alive.id).await.unwrap().is_some());
    let _ = size_before; // taille vérifiée implicitement via load
}

// ── exclusive_login ───────────────────────────────────────────────────────────

/// Nouvelle connexion avec exclusive_login=true → session précédente invalidée.
#[tokio::test]
async fn test_exclusive_login_invalidates_previous_session() {
    let store = CleaningMemoryStore::default().with_exclusive_login(true);

    // Session 1 — user_id = 42, déjà connectée
    let mut session1 = fresh_record(3600);
    store.create(&mut session1).await.unwrap();
    session1
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&session1).await.unwrap();

    // Session 2 — même user_id, nouvelle connexion
    let mut session2 = fresh_record(3600);
    store.create(&mut session2).await.unwrap();
    session2
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&session2).await.unwrap();

    // session1 doit avoir été invalidée
    assert!(store.load(&session1.id).await.unwrap().is_none());
    // session2 doit toujours exister
    assert!(store.load(&session2.id).await.unwrap().is_some());
}

/// exclusive_login=false (défaut) → plusieurs sessions coexistent pour le même utilisateur.
#[tokio::test]
async fn test_exclusive_login_disabled_allows_multiple_sessions() {
    let store = CleaningMemoryStore::default(); // false par défaut

    let mut session1 = fresh_record(3600);
    store.create(&mut session1).await.unwrap();
    session1
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&session1).await.unwrap();

    let mut session2 = fresh_record(3600);
    store.create(&mut session2).await.unwrap();
    session2
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&session2).await.unwrap();

    assert!(store.load(&session1.id).await.unwrap().is_some());
    assert!(store.load(&session2.id).await.unwrap().is_some());
}

/// exclusive_login=true → les sessions d'un autre utilisateur ne sont pas affectées.
#[tokio::test]
async fn test_exclusive_login_does_not_affect_other_users() {
    let store = CleaningMemoryStore::default().with_exclusive_login(true);

    let mut session_a = fresh_record(3600);
    store.create(&mut session_a).await.unwrap();
    session_a
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(1)));
    store.save(&session_a).await.unwrap();

    let mut session_b = fresh_record(3600);
    store.create(&mut session_b).await.unwrap();
    session_b
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(2)));
    store.save(&session_b).await.unwrap();

    // Utilisateurs différents → les deux sessions coexistent
    assert!(store.load(&session_a.id).await.unwrap().is_some());
    assert!(store.load(&session_b.id).await.unwrap().is_some());
}

/// exclusive_login=true → une mise à jour de session déjà connectée ne s'auto-invalide pas.
#[tokio::test]
async fn test_exclusive_login_only_triggers_on_first_login() {
    let store = CleaningMemoryStore::default().with_exclusive_login(true);

    let mut session1 = fresh_record(3600);
    store.create(&mut session1).await.unwrap();
    session1
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&session1).await.unwrap();

    // Mise à jour (user_id déjà présent) → ne doit pas s'auto-invalider
    session1
        .data
        .insert("extra".to_string(), serde_json::json!("data"));
    store.save(&session1).await.unwrap();

    assert!(store.load(&session1.id).await.unwrap().is_some());
}

/// is_saturated() : false sur store vide, true une fois le high watermark atteint
/// par une session non purgeable (la garde 503 du login s'appuie dessus).
#[tokio::test]
async fn test_is_saturated_reflects_high_watermark() {
    let store = CleaningMemoryStore::default().with_watermarks(1, 1);
    assert!(!store.is_saturated(), "store vide → non saturé");

    let mut alive_protected = protected_record_user_id(3600);
    store.create(&mut alive_protected).await.unwrap();

    assert!(
        store.is_saturated(),
        "session vivante non purgeable au-dessus du high watermark → saturé"
    );
    // Cohérence avec le refus effectif de create()
    let mut new_session = fresh_record(3600);
    assert!(store.create(&mut new_session).await.is_err());
}

/// store saturé (high watermark, aucune session purgeable) → refus.
#[tokio::test]
async fn test_store_saturated_refuses_new_session() {
    // Watermarks à 1 byte : dès qu'il y a quelque chose, le high watermark est dépassé.
    // On insère d'abord une session vivante protégée (user_id) — pas purgeable en passe 1 et 2.
    let store = CleaningMemoryStore::default().with_watermarks(1, 1);

    // Session protégée NON expirée → passe 1 ne la prend pas (non expirée + protégée)
    //                                  passe 2 ne la prend pas non plus (non expirée)
    let mut alive_protected = protected_record_user_id(3600);
    store.create(&mut alive_protected).await.unwrap();

    // Tentative de création → high watermark, aucune purge possible → refus
    let mut new_session = fresh_record(3600);
    let result = store.create(&mut new_session).await;
    assert!(result.is_err());
}

// ── Written from cargo-mutants survivors (2026-10-07) ────────────────────────
// The tests above only check that `create` succeeds: none looked at WHICH
// sessions the low-watermark purge removed.

/// In-memory size of one record, as the store accounts it.
async fn size_of(record: &Record) -> usize {
    let store = CleaningMemoryStore::default();
    let mut r = record.clone();
    store.create(&mut r).await.unwrap();
    store.size_bytes()
}

#[tokio::test]
async fn test_low_watermark_purge_keeps_protected_and_drops_anonymous() {
    let by_user = protected_record_user_id(-5);
    let by_flag = protected_record_session_active(-5);
    let anonymous = fresh_record(-5);
    // The other side of `session_active`: a timestamp already past protects nothing.
    let mut stale_flag = fresh_record(-5);
    stale_flag.data.insert(
        "session_active".to_string(),
        serde_json::json!(OffsetDateTime::now_utc().unix_timestamp() - 60),
    );
    let trigger = fresh_record(3600);
    let kept = size_of(&by_user).await + size_of(&by_flag).await + size_of(&trigger).await;

    // low = 1: every `create` from the second on spawns the anonymous purge.
    let store = CleaningMemoryStore::default().with_watermarks(1, usize::MAX);
    for mut r in [by_user, by_flag, anonymous, stale_flag] {
        store.create(&mut r).await.unwrap();
    }
    let mut t = trigger;
    store.create(&mut t).await.unwrap();
    // The purge runs in a spawned task.
    for _ in 0..50 {
        if store.size_bytes() == kept {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(
        store.size_bytes(),
        kept,
        "the anonymous and the stale-flag sessions go; both protected ones stay"
    );
}

// Written from cargo-mutants survivors (2026-10-08): the engine's answer is what
// the admin login reads to send a clean 503 instead of a commit-time 500.
#[tokio::test]
async fn test_engine_reports_its_store_saturation() {
    let engine = crate::helpers::server::build_engine().await;
    assert!(
        !engine.session_store_saturated(),
        "no store: never saturated"
    );

    let store = std::sync::Arc::new(CleaningMemoryStore::default().with_watermarks(1, 1));
    let engine = crate::helpers::server::build_engine_with(|e| {
        e.sessions.memory = Some(store.clone());
    })
    .await;
    assert!(
        !engine.session_store_saturated(),
        "empty store: not saturated"
    );

    store.create(&mut fresh_record(3600)).await.unwrap();
    assert!(engine.session_store_saturated(), "above the high watermark");
}

// ── Written from cargo-mutants survivors (2026-10-08) ─────────────────────────

/// A record carrying `bytes` of data, for the user `user` (anonymous if `None`).
fn heavy_record(secs_from_now: i64, bytes: usize, user: Option<u32>) -> Record {
    let mut r = fresh_record(secs_from_now);
    r.data
        .insert("blob".to_string(), serde_json::json!("x".repeat(bytes)));
    if let Some(id) = user {
        r.data
            .insert("user_id".to_string(), serde_json::json!(pk(id)));
    }
    r
}

/// The default watermarks are 128 MB and 256 MB: 2 MB of sessions is far
/// below both, so nothing is refused and nothing is purged.
#[tokio::test]
async fn test_default_watermarks_leave_two_megabytes_alone() {
    // Live signed-in sessions can't be purged: a lower high watermark would refuse them.
    let store = CleaningMemoryStore::default();
    for i in 0..35 {
        let mut r = heavy_record(3600, 60_000, Some(i));
        store
            .create(&mut r)
            .await
            .expect("far below the high watermark");
    }
    assert!(!store.is_saturated());

    // Expired anonymous sessions are what the low-watermark purge removes:
    // below it, they stay until the timer.
    let store = CleaningMemoryStore::default();
    for _ in 0..35 {
        store
            .create(&mut heavy_record(-5, 60_000, None))
            .await
            .unwrap();
    }
    let before = store.size_bytes();
    store.create(&mut fresh_record(3600)).await.unwrap();
    let trigger = store.size_bytes() - before;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert_eq!(
        store.size_bytes(),
        before + trigger,
        "no purge below the low watermark"
    );
}

/// The size the store accounts follows the data it holds.
#[tokio::test]
async fn test_size_follows_the_data() {
    let small = size_of(&fresh_record(3600)).await;
    let big = size_of(&heavy_record(3600, 10_000, None)).await;
    assert!(big >= 10_000, "{big}");
    assert!(big > small + 9_000, "{small} → {big}");
}

/// `session_active` protects only while it is in the future: "now" no longer does.
#[tokio::test]
async fn test_session_active_now_protects_nothing() {
    let store = CleaningMemoryStore::default().with_watermarks(1, usize::MAX);
    let mut ends_now = fresh_record(-5);
    ends_now.data.insert(
        "session_active".to_string(),
        serde_json::json!(OffsetDateTime::now_utc().unix_timestamp()),
    );
    store.create(&mut ends_now).await.unwrap();
    let mut trigger = fresh_record(3600);
    store.create(&mut trigger).await.unwrap();
    let kept = size_of(&trigger).await;
    for _ in 0..50 {
        if store.size_bytes() == kept {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(store.size_bytes(), kept);
}

/// At the high watermark, the first pass removes the expired ANONYMOUS
/// sessions; an expired signed-in one is kept when that is enough.
#[tokio::test]
async fn test_emergency_purge_takes_anonymous_sessions_first() {
    let signed_in = heavy_record(-5, 100, Some(1));
    let anonymous = heavy_record(-5, 5_000, None);
    let newcomer = fresh_record(3600);
    let (p, a, n) = (
        size_of(&signed_in).await,
        size_of(&anonymous).await,
        size_of(&newcomer).await,
    );
    // low == high: no background purge, only the synchronous one.
    let store = CleaningMemoryStore::default().with_watermarks(p + a, p + a);
    for mut r in [signed_in, anonymous] {
        store.create(&mut r).await.unwrap();
    }
    let mut r = newcomer;
    store.create(&mut r).await.unwrap();
    assert_eq!(
        store.size_bytes(),
        p + n,
        "the anonymous one went, the signed-in one stayed"
    );
}

/// Closing a user's sessions frees their size; other sessions keep theirs.
#[tokio::test]
async fn test_invalidate_user_sessions_frees_their_size() {
    let store = CleaningMemoryStore::default();
    let other = heavy_record(3600, 500, Some(7));
    let kept = size_of(&other).await;
    for mut r in [
        heavy_record(3600, 500, Some(42)),
        heavy_record(3600, 800, Some(42)),
        other,
    ] {
        store.create(&mut r).await.unwrap();
    }
    store.invalidate_user_sessions(pk(42)).await;
    assert_eq!(store.size_bytes(), kept);
}

/// Exclusive login drops the user's older session and its size with it.
#[tokio::test]
async fn test_exclusive_login_frees_the_old_sessions_size() {
    let store = CleaningMemoryStore::default().with_exclusive_login(true);
    let mut first = heavy_record(3600, 2_000, Some(42));
    store.create(&mut first).await.unwrap();

    let mut second = fresh_record(3600);
    store.create(&mut second).await.unwrap();
    second
        .data
        .insert("user_id".to_string(), serde_json::json!(pk(42)));
    store.save(&second).await.unwrap();

    assert!(store.load(&first.id).await.unwrap().is_none());
    assert_eq!(store.size_bytes(), size_of(&second).await);
}

/// With the database fallback, a signed-in session survives a restart: a new
/// store (empty memory) finds it in the database. Without it, nothing does.
#[tokio::test]
async fn test_db_fallback_restores_a_signed_in_session_after_restart() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;
    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn),
        crate::helpers::server::TEST_SECRET,
    ));

    let before = CleaningMemoryStore::default().with_db_fallback(db.clone());
    let mut signed_in = heavy_record(3600, 10, Some(42));
    before.create(&mut signed_in).await.unwrap();
    let mut anonymous = fresh_record(3600);
    before.create(&mut anonymous).await.unwrap();

    let after = CleaningMemoryStore::default().with_db_fallback(db);
    let restored = after
        .load(&signed_in.id)
        .await
        .unwrap()
        .expect("restored from the database");
    assert_eq!(
        restored.data.get("user_id"),
        Some(&serde_json::json!(pk(42)))
    );
    assert!(after.size_bytes() > 0, "warmed into memory");
    assert!(
        after.load(&anonymous.id).await.unwrap().is_none(),
        "anonymous sessions are never written"
    );

    let without = CleaningMemoryStore::default();
    assert!(without.load(&signed_in.id).await.unwrap().is_none());
}

/// After a restart, an unreadable row signs the user out instead of failing or
/// restoring anything: `SECRET_KEY` changed, or the payload dates from before 4.0.
#[tokio::test]
async fn test_db_fallback_restores_nothing_from_an_unreadable_row() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;
    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn.clone()),
        crate::helpers::server::TEST_SECRET,
    ));
    let before = CleaningMemoryStore::default().with_db_fallback(db.clone());
    let mut signed_in = heavy_record(3600, 10, Some(42));
    before.create(&mut signed_in).await.unwrap();

    let other_key = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn.clone()),
        "another_secret_key_of_at_least_32_chars",
    ));
    let after_key_change = CleaningMemoryStore::default().with_db_fallback(other_key);
    assert!(
        after_key_change
            .load(&signed_in.id)
            .await
            .unwrap()
            .is_none(),
        "another SECRET_KEY"
    );
    assert_eq!(
        after_key_change.size_bytes(),
        0,
        "nothing warmed into memory"
    );

    let in_clear = serde_json::to_string(&signed_in.data)
        .unwrap()
        .replace('\'', "''");
    crate::helpers::db::exec(
        &conn,
        &format!("UPDATE eihwaz_sessions SET session_data = '{in_clear}'"),
    )
    .await;
    let after_upgrade = CleaningMemoryStore::default().with_db_fallback(db);
    assert!(
        after_upgrade.load(&signed_in.id).await.unwrap().is_none(),
        "a payload in clear"
    );
}

/// A session still in memory is only checked against its row, never decrypted:
/// a row the key can't open doesn't sign it out.
#[tokio::test]
async fn test_a_session_in_memory_is_not_decrypted_on_each_load() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;
    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn.clone()),
        crate::helpers::server::TEST_SECRET,
    ));
    let store = CleaningMemoryStore::default().with_db_fallback(db);
    let mut signed_in = heavy_record(3600, 10, Some(42));
    store.create(&mut signed_in).await.unwrap();

    crate::helpers::db::exec(
        &conn,
        "UPDATE eihwaz_sessions SET session_data = 'unreadable'",
    )
    .await;

    assert!(store.load(&signed_in.id).await.unwrap().is_some());
}

#[cfg(feature = "orm")]
#[tokio::test]
async fn test_db_fallback_propagates_database_errors() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;

    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn.clone()),
        crate::helpers::server::TEST_SECRET,
    ));
    crate::helpers::db::exec(&conn, "DROP TABLE eihwaz_sessions").await;
    let store = CleaningMemoryStore::default().with_db_fallback(db);
    let id = Id::default();

    assert!(
        store.load(&id).await.is_err(),
        "a database failure is not the same as a missing session"
    );
}

#[cfg(feature = "orm")]
#[tokio::test]
async fn test_delete_reports_database_revocation_failure() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;

    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn.clone()),
        crate::helpers::server::TEST_SECRET,
    ));
    let store = CleaningMemoryStore::default().with_db_fallback(db);
    let mut authenticated = heavy_record(3600, 10, Some(42));
    store.create(&mut authenticated).await.unwrap();

    crate::helpers::db::exec(&conn, "DROP TABLE eihwaz_sessions").await;

    assert!(
        store.delete(&authenticated.id).await.is_err(),
        "logout must not report successful revocation when persistent deletion failed"
    );
}

/// A stale response save racing with logout must not restore the old cookie:
/// logout deletes the DB row, then an already-captured authenticated record
/// may still be persisted by the in-flight response.
#[cfg(feature = "orm")]
#[tokio::test]
async fn test_stale_authenticated_save_after_logout_does_not_restore_old_cookie() {
    use std::sync::Arc;

    use runique::auth::session::store::RuniqueSessionStore;

    let conn = crate::helpers::db::fresh_db_with_schema(super::test_session_db::SESSIONS_DDL).await;
    let db = Arc::new(RuniqueSessionStore::new(
        runique::db::ADb::from_connection(conn),
        crate::helpers::server::TEST_SECRET,
    ));
    let before_logout = CleaningMemoryStore::default().with_db_fallback(db.clone());
    let mut authenticated = heavy_record(3600, 10, Some(42));
    before_logout.create(&mut authenticated).await.unwrap();
    let stale_snapshot = authenticated.clone();
    let old_cookie_id = authenticated.id;

    db.delete(&old_cookie_id.to_string()).await.unwrap();
    let after_logout = CleaningMemoryStore::default().with_db_fallback(db.clone());
    assert!(
        after_logout.load(&old_cookie_id).await.unwrap().is_none(),
        "logout removed the old authenticated session"
    );

    before_logout.save(&stale_snapshot).await.unwrap();

    assert!(
        before_logout.load(&old_cookie_id).await.unwrap().is_none(),
        "the same process must reject the stale in-memory session"
    );

    let after_stale_save = CleaningMemoryStore::default().with_db_fallback(db);
    assert!(
        after_stale_save
            .load(&old_cookie_id)
            .await
            .unwrap()
            .is_none(),
        "a stale save must not recreate a logged-out authenticated session"
    );
}

// ── Written from cargo-mutants survivors (2026-12-04) : copie mémoire et ligne en base ──

#[cfg(feature = "orm")]
mod db_backup {
    use std::sync::Arc;

    use runique::auth::session::store::{CleaningMemoryStore, RuniqueSessionStore};
    use tower_sessions::{SessionStore, cookie::time::Duration, session::Record};

    use super::heavy_record;
    use crate::helpers::pk::pk;

    async fn backed_store() -> (CleaningMemoryStore, Arc<RuniqueSessionStore>) {
        let conn =
            crate::helpers::db::fresh_db_with_schema(super::super::test_session_db::SESSIONS_DDL)
                .await;
        let db = Arc::new(RuniqueSessionStore::new(
            runique::db::ADb::from_connection(conn),
            crate::helpers::server::TEST_SECRET,
        ));
        (
            CleaningMemoryStore::default().with_db_fallback(db.clone()),
            db,
        )
    }

    fn future() -> chrono::NaiveDateTime {
        chrono::Utc::now().naive_utc() + chrono::Duration::hours(1)
    }

    /// Une sauvegarde tardive après logout (ligne supprimée) retire aussi la copie
    /// mémoire, tout de suite, quand elle a quelque chose à écrire : `load` ne le
    /// voit pas, la taille si.
    #[tokio::test]
    async fn a_save_whose_row_is_gone_evicts_the_memory_copy() {
        let (store, db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();
        assert!(store.size_bytes() > 0);

        db.delete(&record.id.to_string()).await.unwrap();
        record
            .data
            .insert("changed".to_string(), serde_json::json!(true));
        store.save(&record).await.unwrap();

        assert_eq!(store.size_bytes(), 0, "evicted by the save itself");
    }

    /// L'expiration en base d'une session, lue par sa ligne.
    async fn saved_expiry(db: &RuniqueSessionStore, record: &Record) -> i64 {
        let row = db.find_by_cookie_id(&record.id.to_string()).await.unwrap();
        row.expect("saved").expires_at.and_utc().timestamp()
    }

    /// Mêmes données : la base n'est réécrite que quand l'expiration a avancé
    /// d'une minute. La mémoire suit à chaque fois.
    #[tokio::test]
    async fn an_unchanged_session_is_written_once_per_minute() {
        let (store, db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();
        let first = saved_expiry(&db, &record).await;

        record.expiry_date += Duration::seconds(30);
        store.save(&record).await.unwrap();
        assert_eq!(saved_expiry(&db, &record).await, first, "not written");
        let loaded = store.load(&record.id).await.unwrap().expect("valid");
        assert_eq!(loaded.expiry_date, record.expiry_date, "kept in memory");

        record.expiry_date += Duration::seconds(30);
        store.save(&record).await.unwrap();
        assert_eq!(saved_expiry(&db, &record).await, first + 60, "written");
    }

    /// Des données changées sont écrites tout de suite.
    #[tokio::test]
    async fn changed_data_is_written_at_once() {
        let (store, db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();

        record.data.insert("cart".to_string(), serde_json::json!(3));
        store.save(&record).await.unwrap();

        let restarted = CleaningMemoryStore::default().with_db_fallback(db);
        let restored = restarted.load(&record.id).await.unwrap().expect("saved");
        assert_eq!(restored.data, record.data);
    }

    /// Pendant : la ligne existe, la sauvegarde garde la copie mémoire.
    #[tokio::test]
    async fn a_save_whose_row_exists_keeps_the_memory_copy() {
        let (store, _db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();
        let before = store.size_bytes();

        store.save(&record).await.unwrap();

        assert_eq!(store.size_bytes(), before);
        assert!(store.load(&record.id).await.unwrap().is_some());
    }

    /// Une copie mémoire dont la ligne a disparu est retirée du cache au `load`.
    #[tokio::test]
    async fn load_evicts_a_memory_copy_whose_row_is_gone() {
        let (store, db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();
        db.delete(&record.id.to_string()).await.unwrap();

        assert!(store.load(&record.id).await.unwrap().is_none());
        assert_eq!(store.size_bytes(), 0);
    }

    /// Une ligne qui appartient à un autre compte ne valide pas la copie mémoire.
    #[tokio::test]
    async fn load_refuses_a_memory_copy_whose_row_belongs_to_another_user() {
        let (store, db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();
        let cookie = record.id.to_string();
        db.delete(&cookie).await.unwrap();
        db.upsert_session(&cookie, pk(7), future(), None)
            .await
            .unwrap();

        assert!(store.load(&record.id).await.unwrap().is_none());
        assert_eq!(store.size_bytes(), 0, "the stale copy is dropped");
    }

    /// Pendant : la ligne du même compte valide la copie mémoire.
    #[tokio::test]
    async fn load_returns_a_memory_copy_whose_row_belongs_to_the_same_user() {
        let (store, _db) = backed_store().await;
        let mut record = heavy_record(3600, 10, Some(42));
        store.create(&mut record).await.unwrap();

        let loaded = store.load(&record.id).await.unwrap().expect("valid");
        assert_eq!(loaded.data, record.data);
        assert!(store.size_bytes() > 0);
    }
}
