use super::{parse_rank, rank_choices};
use crate::{
    admin::router::account::summary::rank_label, auth::permissions::rank::Rang, translation::t,
};

#[test]
fn a_form_value_names_a_rank_except_the_superuser() {
    assert_eq!(parse_rank("lambda"), Some(Rang::Lambda));
    assert_eq!(parse_rank("admin"), Some(Rang::Admin));
    assert_eq!(parse_rank("dirigeant"), Some(Rang::Dirigeant));
    for refused in ["superuser", "", "Lambda", "ADMIN", "lambda ", "xyzzy"] {
        assert_eq!(parse_rank(refused), None, "{refused:?}");
    }
}

fn offered(actor: Rang) -> Vec<(&'static str, String)> {
    rank_choices(actor)
}

fn label(rang: Rang) -> String {
    t(rank_label(rang)).into_owned()
}

#[test]
fn a_rank_is_offered_only_below_the_actor_and_from_the_dirigeant_up() {
    assert!(offered(Rang::Lambda).is_empty());
    assert!(offered(Rang::Admin).is_empty(), "an admin gives no rank");
    assert_eq!(
        offered(Rang::Dirigeant),
        [
            ("lambda", label(Rang::Lambda)),
            ("admin", label(Rang::Admin))
        ]
    );
    assert_eq!(
        offered(Rang::Superuser),
        [
            ("lambda", label(Rang::Lambda)),
            ("admin", label(Rang::Admin)),
            ("dirigeant", label(Rang::Dirigeant)),
        ]
    );
}

#[test]
fn each_offered_rank_has_its_own_non_empty_label() {
    let choices = offered(Rang::Superuser);
    for (value, text) in &choices {
        assert!(!text.is_empty(), "{value}");
        assert_ne!(text, "xyzzy");
    }
    assert_ne!(choices[0].1, choices[1].1);
    assert_ne!(choices[1].1, choices[2].1);
}
