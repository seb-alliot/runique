use super::*;

const RANKS: [Rank; 4] = [Rank::Member, Rank::Admin, Rank::Director, Rank::Superuser];

// Each rank has its own message, and that message exists: a key without
// one would show as the key itself.
#[test]
fn each_rank_has_its_own_message() {
    let mut seen = std::collections::HashSet::new();
    for rank in RANKS {
        let key = rank_label(rank);
        assert!(seen.insert(key), "{rank:?} shares {key}");
        assert_ne!(t(key), key, "{rank:?}: no message for {key}");
    }
}

// The message follows the rank's name in forms and templates.
#[test]
fn the_message_of_a_rank_is_named_after_it() {
    for rank in RANKS {
        assert!(
            rank_label(rank).ends_with(&format!(".{}", rank_key(rank))),
            "{rank:?}: {}",
            rank_label(rank)
        );
    }
}
