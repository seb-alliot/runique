use super::*;

const RANKS: [Rang; 4] = [Rang::Lambda, Rang::Admin, Rang::Dirigeant, Rang::Superuser];

// Each rank has its own message, and that message exists: a key without
// one would show as the key itself.
#[test]
fn each_rank_has_its_own_message() {
    let mut seen = std::collections::HashSet::new();
    for rang in RANKS {
        let key = rank_label(rang);
        assert!(seen.insert(key), "{rang:?} shares {key}");
        assert_ne!(t(key), key, "{rang:?}: no message for {key}");
    }
}

// The message follows the rank's name in forms and templates.
#[test]
fn the_message_of_a_rank_is_named_after_it() {
    for rang in RANKS {
        assert!(
            rank_label(rang).ends_with(&format!(".{}", rank_key(rang))),
            "{rang:?}: {}",
            rank_label(rang)
        );
    }
}
