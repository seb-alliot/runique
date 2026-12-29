use super::{parse_rank, rank_choices};
use crate::{
    admin::router::account::summary::rank_label, auth::permissions::rank::Rank, translation::t,
};

#[test]
fn a_form_value_names_a_rank_except_the_superuser() {
    assert_eq!(parse_rank("member"), Some(Rank::Member));
    assert_eq!(parse_rank("admin"), Some(Rank::Admin));
    assert_eq!(parse_rank("director"), Some(Rank::Director));
    for refused in ["superuser", "", "Member", "ADMIN", "member ", "xyzzy"] {
        assert_eq!(parse_rank(refused), None, "{refused:?}");
    }
}

fn offered(actor: Rank) -> Vec<(&'static str, String)> {
    rank_choices(actor)
}

fn label(rank: Rank) -> String {
    t(rank_label(rank)).into_owned()
}

#[test]
fn a_rank_is_offered_only_below_the_actor_and_from_the_director_up() {
    assert!(offered(Rank::Member).is_empty());
    assert!(offered(Rank::Admin).is_empty(), "an admin gives no rank");
    assert_eq!(
        offered(Rank::Director),
        [
            ("member", label(Rank::Member)),
            ("admin", label(Rank::Admin))
        ]
    );
    assert_eq!(
        offered(Rank::Superuser),
        [
            ("member", label(Rank::Member)),
            ("admin", label(Rank::Admin)),
            ("director", label(Rank::Director)),
        ]
    );
}

#[test]
fn each_offered_rank_has_its_own_non_empty_label() {
    let choices = offered(Rank::Superuser);
    for (value, text) in &choices {
        assert!(!text.is_empty(), "{value}");
        assert_ne!(text, "xyzzy");
    }
    assert_ne!(choices[0].1, choices[1].1);
    assert_ne!(choices[1].1, choices[2].1);
}
