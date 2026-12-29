use super::*;

const OUTPUT: &str = "RdescudvJCsgt3ub+b+dWRWJTmaaJObG";

/// A hash string naming these costs, never hashed: only parsed.
fn argon2_naming(m: u32, t: u32, p: u32) -> String {
    format!("$argon2id$v=19$m={m},t={t},p={p}$c29tZXNhbHQ${OUTPUT}")
}

fn argon2_allows(m: u32, t: u32, p: u32) -> bool {
    argon2_cost_allowed(&PasswordHash::new(&argon2_naming(m, t, p)).unwrap())
}

/// A real hash of "secret" at these costs, cheap ones only.
fn argon2_real(m: u32, t: u32, p: u32) -> String {
    Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(m, t, p, None).unwrap(),
    )
    .hash_password(b"secret")
    .unwrap()
    .to_string()
}

#[test]
fn argon2_costs_at_each_bound_are_allowed() {
    assert!(argon2_allows(
        MAX_ARGON2_M_COST_KIB,
        MAX_ARGON2_T_COST,
        MAX_ARGON2_P_COST
    ));
    assert!(argon2_allows(8, 1, 1));
    assert!(argon2_allows(MAX_ARGON2_M_COST_KIB, 1, 1));
    assert!(argon2_allows(32, MAX_ARGON2_T_COST, 1));
    assert!(argon2_allows(32, 1, MAX_ARGON2_P_COST));
}

/// One cost over its bound, the two others within: each alone refuses.
#[test]
fn argon2_one_cost_over_its_bound_is_refused_whatever_the_others() {
    let (m, t, p) = (MAX_ARGON2_M_COST_KIB, MAX_ARGON2_T_COST, MAX_ARGON2_P_COST);
    assert!(!argon2_allows(m + 1, t, p), "memory alone");
    assert!(!argon2_allows(m, t + 1, p), "time alone");
    assert!(!argon2_allows(m, t, p + 1), "lanes alone");
    assert!(!argon2_allows(m + 1, 1, 1), "memory alone, the others low");
    assert!(!argon2_allows(8, t + 1, 1), "time alone, the others low");
    assert!(!argon2_allows(40, 1, p + 1), "lanes alone, the others low");
    assert!(!argon2_allows(m + 1, t + 1, p + 1), "all three");
}

#[test]
fn argon2_costs_that_do_not_parse_are_refused() {
    assert!(!argon2_allows(7, 1, 1), "memory under the minimum");
    assert!(!argon2_allows(8, 0, 1), "no pass");
}

/// A valid hash asking for too much is refused before it runs: refusing
/// is not a failed check, the password is the right one.
#[test]
fn a_valid_argon2_hash_asking_for_more_than_runique_allows_is_never_verified() {
    let base = BaseHash::new();
    let ok_time = argon2_real(8, MAX_ARGON2_T_COST, 1);
    assert!(base.verify("secret", &ok_time), "time at the bound");
    assert!(!base.verify("other", &ok_time), "wrong password");

    let too_long = argon2_real(8, MAX_ARGON2_T_COST + 1, 1);
    assert!(!base.verify("secret", &too_long), "time over the bound");

    let ok_lanes = argon2_real(8 * MAX_ARGON2_P_COST, 1, MAX_ARGON2_P_COST);
    assert!(base.verify("secret", &ok_lanes), "lanes at the bound");
    let too_wide = argon2_real(8 * (MAX_ARGON2_P_COST + 1), 1, MAX_ARGON2_P_COST + 1);
    assert!(!base.verify("secret", &too_wide), "lanes over the bound");
}

#[test]
fn bcrypt_costs_up_to_the_bound_are_allowed() {
    let hash =
        |cost: &str| format!("$2b${cost}$abcdefghijklmnopqrstuuABCDEFGHIJKLMNOPQRSTUVWXYZ01234");
    assert!(bcrypt_cost_allowed(&hash("04")));
    assert!(bcrypt_cost_allowed(&hash("12")));
    assert!(bcrypt_cost_allowed(&hash("14")));
    assert!(!bcrypt_cost_allowed(&hash("15")));
    assert!(!bcrypt_cost_allowed(&hash("31")));
    assert!(!bcrypt_cost_allowed(&hash("99")));
}

#[test]
fn a_bcrypt_hash_without_a_readable_cost_is_refused() {
    assert!(!bcrypt_cost_allowed(""));
    assert!(!bcrypt_cost_allowed("$2b$"));
    assert!(!bcrypt_cost_allowed("$2b$1"));
    assert!(!bcrypt_cost_allowed("$2b$ab$rest"));
}

/// A real bcrypt hash at the cheapest cost still verifies, the wrong
/// password still fails: the cost check refuses nothing it should accept.
#[test]
fn a_cheap_bcrypt_hash_verifies_the_right_password_only() {
    let hash = bcrypt::hash("secret", 4).unwrap();
    let base = BaseHash::new();
    assert!(base.verify("secret", &hash));
    assert!(!base.verify("other", &hash));
}
