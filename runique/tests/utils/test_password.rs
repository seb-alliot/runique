// Tests pour BaseHash, PasswordService, PasswordConfig
//
// Note: bcrypt (DEFAULT_COST=12) and scrypt are too slow to be
// tested in round-trip. We limit to Argon2 for hash+verify tests.
// Les autres algorithmes sont couverts via detect_algorithm / is_already_hashed.

use runique::security::password::{
    AutoConfig, BaseHash, External, Manual, PasswordConfig, PasswordService,
};

// ═══════════════════════════════════════════════════════════════
// BaseHash — detect_algorithm (pure, pas d'IO)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_detect_argon2id() {
    let bh = BaseHash::new();
    assert_eq!(bh.detect_algorithm("$argon2id$v=19$..."), Some("argon2"));
}

#[test]
fn test_detect_argon2i() {
    let bh = BaseHash::new();
    assert_eq!(bh.detect_algorithm("$argon2i$v=19$..."), Some("argon2"));
}

#[test]
fn test_detect_bcrypt_2b() {
    let bh = BaseHash::new();
    assert_eq!(bh.detect_algorithm("$2b$12$fakehash"), Some("bcrypt"));
}

#[test]
fn test_detect_bcrypt_2a() {
    let bh = BaseHash::new();
    assert_eq!(bh.detect_algorithm("$2a$12$fakehash"), Some("bcrypt"));
}

#[test]
fn test_detect_scrypt() {
    let bh = BaseHash::new();
    assert_eq!(bh.detect_algorithm("$scrypt$ln=17,..."), Some("scrypt"));
}

#[test]
fn test_detect_texte_inconnu_retourne_none() {
    let bh = BaseHash::new();
    assert!(bh.detect_algorithm("motdepasse").is_none());
}

#[test]
fn test_detect_vide_retourne_none() {
    let bh = BaseHash::new();
    assert!(bh.detect_algorithm("").is_none());
}

// ═══════════════════════════════════════════════════════════════
// BaseHash — verify avec hash invalide
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_verify_hash_invalide_retourne_false() {
    let bh = BaseHash::new();
    assert!(!bh.verify("password", "pas-un-hash"));
}

#[test]
fn test_verify_vide_retourne_false() {
    let bh = BaseHash::new();
    assert!(!bh.verify("password", ""));
}

/// An unrecognized stored value must cost an Argon2 check, like a missing
/// account: answering at once would tell corrupted hashes apart. A lower
/// bound only, so a slow machine can't make it fail.
#[test]
fn test_verify_prefixe_inconnu_coute_une_verification_argon2() {
    use std::time::Instant;
    let bh = BaseHash::new();
    let argon2 = (0..3)
        .map(|_| {
            let start = Instant::now();
            let _ = bh.verify("password", runique::security::password::dummy_hash());
            start.elapsed()
        })
        .min()
        .unwrap();
    for stored in ["pas-un-hash", ""] {
        let start = Instant::now();
        assert!(!bh.verify("password", stored));
        assert!(
            start.elapsed() * 4 >= argon2,
            "{stored:?} answered too fast"
        );
    }
}

// ═══════════════════════════════════════════════════════════════
// PasswordService — is_already_hashed
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_is_already_hashed_argon2id() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_already_hashed("$argon2id$v=19$..."));
}

#[test]
fn test_is_already_hashed_argon2i() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_already_hashed("$argon2i$v=19$..."));
}

#[test]
fn test_is_already_hashed_argon2d() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_already_hashed("$argon2d$v=19$..."));
}

#[test]
fn test_is_already_hashed_bcrypt() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_already_hashed("$2b$12$somehash"));
}

#[test]
fn test_is_already_hashed_scrypt() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_already_hashed("$scrypt$ln=17,..."));
}

#[test]
fn test_is_already_hashed_plaintext_false() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(!svc.is_already_hashed("motdepasse"));
}

#[test]
fn test_is_already_hashed_vide_false() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(!svc.is_already_hashed(""));
}

// ═══════════════════════════════════════════════════════════════
// PasswordService — hash + verify Argon2 (round-trip)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_argon2_hash_produit_prefixe_argon2() {
    let svc = PasswordService::new(PasswordConfig::auto());
    let hash = svc.hash("motdepasse_secret").unwrap();
    assert!(hash.starts_with("$argon2"));
}

#[test]
fn test_argon2_verify_correct() {
    let svc = PasswordService::new(PasswordConfig::auto());
    let hash = svc.hash("correct").unwrap();
    assert!(svc.verify("correct", &hash));
}

#[test]
fn test_argon2_verify_incorrect_false() {
    let svc = PasswordService::new(PasswordConfig::auto());
    let hash = svc.hash("bon").unwrap();
    assert!(!svc.verify("mauvais", &hash));
}

#[test]
fn test_hash_vide_retourne_erreur() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.hash("").is_err());
}

#[test]
fn test_hash_ressemblant_a_argon2_retourne_erreur() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.hash("$argon2id$fake_input").is_err());
}

#[test]
fn test_hash_ressemblant_a_bcrypt_retourne_erreur() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.hash("$2b$12$deja_hache").is_err());
}

// ═══════════════════════════════════════════════════════════════
// PasswordService — is_algorithm_current
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_is_algorithm_current_argon2_correspond() {
    let svc = PasswordService::new(PasswordConfig::auto()); // algo=Argon2
    let hash = svc.hash("test").unwrap();
    assert!(svc.is_algorithm_current(&hash));
}

#[test]
fn test_is_algorithm_current_bcrypt_ne_correspond_pas_a_argon2() {
    let svc = PasswordService::new(PasswordConfig::auto()); // algo=Argon2
    assert!(!svc.is_algorithm_current("$2b$12$fakebcrypthash"));
}

#[test]
fn test_is_algorithm_current_manual_toujours_true() {
    let svc = PasswordService::new(PasswordConfig::manual(Manual::Argon2));
    // Manual mode → always true (no detection)
    assert!(svc.is_algorithm_current("$2b$12$nimportequoi"));
}

// Only "outdated" when certain — anything else would rewrite the password at
// every sign-in.
#[test]
fn test_is_algorithm_current_unknown_prefix_is_left_alone() {
    let svc = PasswordService::new(PasswordConfig::auto());
    assert!(svc.is_algorithm_current("pbkdf2_sha256$600000$salt$hash"));
}

#[derive(Debug, Clone)]
struct Reversed;

impl runique::security::password::PasswordHasher for Reversed {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(password.chars().rev().collect())
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        password.chars().rev().collect::<String>() == hash
    }
    fn is_hash(&self, _: &str) -> bool {
        false
    }
    fn algorithm_name(&self) -> &str {
        "reversed"
    }
}

#[test]
fn test_is_algorithm_current_custom_algorithm_rewrites_a_built_in_hash_only() {
    let svc = PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(
        Reversed,
    ))));
    assert!(!svc.is_algorithm_current("$argon2id$v=19$whatever"));
    assert!(!svc.is_algorithm_current("$2b$12$whatever"));
    assert!(!svc.is_algorithm_current("$scrypt$whatever"));
    assert!(svc.is_algorithm_current("terces"));
}

#[derive(Debug, Clone)]
struct ArgonLooking;

impl runique::security::password::PasswordHasher for ArgonLooking {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!("$argon2-own${password}"))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == format!("$argon2-own${password}")
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("$argon2-own$")
    }
    fn algorithm_name(&self) -> &str {
        "argon-looking"
    }
}

// A custom hash shaped like a built-in one is still its own: rewriting it
// would happen again at every sign-in.
#[test]
fn test_is_algorithm_current_custom_hash_shaped_like_a_built_in_is_kept() {
    let svc = PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(
        ArgonLooking,
    ))));
    assert!(svc.is_algorithm_current("$argon2-own$secret"));
    assert!(!svc.is_algorithm_current("$argon2id$v=19$whatever"));
}

#[test]
fn test_custom_algorithm_verifies_its_own_hash_shaped_like_a_built_in() {
    let builtin = PasswordService::new(PasswordConfig::manual(Manual::Argon2))
        .hash("secret")
        .unwrap();
    for svc in [
        PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(
            ArgonLooking,
        )))),
        PasswordService::new(PasswordConfig::manual(Manual::Custom(Box::new(
            ArgonLooking,
        )))),
    ] {
        assert!(svc.verify("secret", "$argon2-own$secret"));
        assert!(!svc.verify("wrong", "$argon2-own$secret"));
        assert!(svc.verify("secret", &builtin));
        assert!(!svc.verify("wrong", &builtin));
    }
}

#[test]
fn test_is_algorithm_current_each_built_in_keeps_its_own_and_rewrites_the_others() {
    let hashes = [
        ("argon2", "$argon2id$v=19$whatever"),
        ("bcrypt", "$2b$12$whatever"),
        ("scrypt", "$scrypt$whatever"),
    ];
    for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
        let name =
            runique::security::password::PasswordHasher::algorithm_name(&algorithm).to_string();
        let svc = PasswordService::new(PasswordConfig::auto_with(algorithm));
        for (owner, hash) in hashes {
            assert_eq!(
                svc.is_algorithm_current(hash),
                owner == name,
                "{name} / {owner}"
            );
        }
    }
}

#[test]
fn test_custom_algorithm_verifies_through_its_own_hasher_in_auto_and_manual() {
    for svc in [
        PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(
            Reversed,
        )))),
        PasswordService::new(PasswordConfig::manual(Manual::Custom(Box::new(Reversed)))),
    ] {
        let hash = svc.hash("secret").unwrap();
        assert_eq!(hash, "terces");
        assert!(svc.verify("secret", &hash));
        assert!(!svc.verify("wrong", &hash));
    }
}

#[test]
fn test_custom_algorithm_still_verifies_a_built_in_hash() {
    let builtin = PasswordService::new(PasswordConfig::manual(Manual::Argon2))
        .hash("secret")
        .unwrap();
    for svc in [
        PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(
            Reversed,
        )))),
        PasswordService::new(PasswordConfig::manual(Manual::Custom(Box::new(Reversed)))),
    ] {
        assert!(svc.verify("secret", &builtin));
        assert!(!svc.verify("wrong", &builtin));
    }
}

// ═══════════════════════════════════════════════════════════════
// PasswordService — mode Manual(Argon2)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_manual_argon2_roundtrip() {
    let svc = PasswordService::new(PasswordConfig::manual(Manual::Argon2));
    let hash = svc.hash("secret").unwrap();
    assert!(svc.verify("secret", &hash));
    assert!(!svc.verify("wrong", &hash));
}

// ═══════════════════════════════════════════════════════════════
// PasswordService — mode Delegated (OAuth)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_delegated_hash_retourne_erreur() {
    let svc = PasswordService::new(PasswordConfig::Delegated(External::GoogleOAuth));
    assert!(svc.hash("password").is_err());
}

#[test]
fn test_delegated_verify_retourne_false() {
    let svc = PasswordService::new(PasswordConfig::Delegated(External::GoogleOAuth));
    assert!(!svc.verify("password", "$argon2id$fake"));
}

// ═══════════════════════════════════════════════════════════════
// PasswordConfig — constructeurs
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_password_config_default_est_auto() {
    assert!(matches!(PasswordConfig::default(), PasswordConfig::Auto(_)));
}

#[test]
fn test_password_config_auto_est_auto() {
    assert!(matches!(PasswordConfig::auto(), PasswordConfig::Auto(_)));
}

#[test]
fn test_password_config_auto_with_bcrypt() {
    let cfg = PasswordConfig::auto_with(Manual::Bcrypt);
    assert!(matches!(cfg, PasswordConfig::Auto(_)));
}

#[test]
fn test_password_config_manual_scrypt() {
    let cfg = PasswordConfig::manual(Manual::Scrypt);
    assert!(matches!(cfg, PasswordConfig::Manual(Manual::Scrypt)));
}

#[test]
fn test_password_config_oauth_google() {
    let cfg = PasswordConfig::Delegated(External::GoogleOAuth);
    assert!(matches!(
        cfg,
        PasswordConfig::Delegated(External::GoogleOAuth)
    ));
}

// ═══════════════════════════════════════════════════════════════
// AutoConfig — default values
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_auto_config_default_algo_argon2() {
    let cfg = AutoConfig::default();
    assert!(matches!(cfg.algorithm, Manual::Argon2));
}

#[test]
fn test_auto_config_default_pas_de_hook() {
    let cfg = AutoConfig::default();
    assert!(cfg.pre_hash_hook.is_none());
}

// ── Written from cargo-mutants survivors (2026-10-02) ───────────────────────

mod guarantees {
    use runique::{
        forms::{FormField, fields::TextField},
        security::password::{
            AutoConfig, BaseHash, PasswordConfig, PasswordHandler, PasswordService, dummy_hash,
        },
    };
    use serial_test::serial;

    /// A scrypt hash of "s3cret" with the cheapest parameters (ln=4), made
    /// outside Rust (Python `hashlib.scrypt`): verification reads its cost
    /// from the hash, so this runs in milliseconds where hashing with the
    /// default cost takes ~30 s in a debug build.
    const SCRYPT_S3CRET: &str =
        "$scrypt$ln=4,r=8,p=1$cnVuaXF1ZXRlc3RzYWx0IQ$IrYGuYkWi1qLJdbUB8hBYvQLZ+VwWD821t29b3yqt9s";

    #[test]
    fn scrypt_verifies_the_right_password_only() {
        let base = BaseHash::new();
        assert!(base.verify("s3cret", SCRYPT_S3CRET), "right password");
        assert!(!base.verify("other", SCRYPT_S3CRET), "wrong password");
    }

    /// The hash an unknown username is checked against, so the response takes
    /// as long as for a real account (no user enumeration by timing).
    #[test]
    fn the_dummy_hash_is_a_real_argon2_hash() {
        assert!(dummy_hash().starts_with("$argon2"), "{}", dummy_hash());
        assert!(!BaseHash::new().verify("anything", dummy_hash()));
    }

    /// Serial: the message is read in the application's language, which the
    /// tests of `test_lang` switch while they run.
    #[test]
    #[serial]
    fn an_empty_password_is_refused_by_default() {
        let service = PasswordService::new(PasswordConfig::auto());
        let err = service.hash("").unwrap_err();
        assert!(
            err.contains("Empty password not allowed"),
            "refused by the policy: {err}"
        );
    }

    #[test]
    fn auto_config_clone_and_debug_keep_its_settings() {
        let config = AutoConfig {
            algorithm: runique::security::password::Manual::Bcrypt,
            ..Default::default()
        };
        assert!(matches!(
            config.clone().algorithm,
            runique::security::password::Manual::Bcrypt
        ));
        assert!(format!("{config:?}").contains("Bcrypt"));
        assert!(matches!(
            PasswordConfig::auto(),
            PasswordConfig::Auto(AutoConfig {
                algorithm: runique::security::password::Manual::Argon2,
                ..
            })
        ));
    }

    #[derive(Clone)]
    struct Plain;

    impl PasswordHandler for Plain {
        fn name(&self) -> &str {
            "plain-handler"
        }
        fn create_field(&self, name: &str) -> Box<dyn FormField> {
            Box::new(TextField::password(name))
        }
        fn validate_input(&self, _input: &str) -> Result<(), String> {
            Ok(())
        }
        fn transform(&self, input: &str) -> Result<String, String> {
            Ok(format!("plain:{input}"))
        }
        fn verify(&self, input: &str, stored: &str) -> bool {
            stored == format!("plain:{input}")
        }
    }

    /// The default `is_hash` of a handler: a stored value is its own only
    /// with a built-in prefix, so a plaintext password never passes for a hash.
    #[test]
    fn a_handlers_default_is_hash_knows_the_builtin_prefixes_only() {
        for hash in [
            "$argon2id$v=19$x",
            "$argon2i$v=19$x",
            "$argon2d$v=19$x",
            "$2b$12$x",
            "$scrypt$ln=4$x",
        ] {
            assert!(Plain.is_hash(hash), "{hash}");
        }
        for plain in [
            "",
            "password",
            "$argon2$x",
            "$scrypt",
            "x$2b$12$x",
            "plain:pw",
        ] {
            assert!(!Plain.is_hash(plain), "{plain}");
        }
    }

    #[test]
    fn a_custom_handler_is_used_and_named() {
        let config = PasswordConfig::custom(Plain);
        let PasswordConfig::Custom(handler) = &config else {
            panic!("custom() gives a Custom config");
        };
        assert!(format!("{handler:?}").contains("plain-handler"));
        let service = PasswordService::new(config);
        assert_eq!(service.hash("pw").unwrap(), "plain:pw");
    }
}

// ═══════════════════════════════════════════════════════════════
// Coût lu dans le hash stocké : borné avant la vérification
// ═══════════════════════════════════════════════════════════════

#[test]
fn an_argon2_hash_at_runiques_cost_verifies_one_asking_for_more_is_refused() {
    let bh = BaseHash::new();
    let hash = bh.hash("secret", &Manual::Argon2).unwrap();
    assert!(bh.verify("secret", &hash));
    // 4 Gio de mémoire : vérifiée, elle ferait tomber le processus.
    let crafted = hash.replacen("m=19456", "m=4194304", 1);
    assert_ne!(crafted, hash);
    assert!(!bh.verify("secret", &crafted));
}

#[test]
fn a_scrypt_hash_at_runiques_cost_verifies_one_asking_for_more_is_refused() {
    let bh = BaseHash::new();
    let hash = bh.hash("secret", &Manual::Scrypt).unwrap();
    assert!(bh.verify("secret", &hash));
    let crafted = hash.replacen("ln=17", "ln=30", 1);
    assert_ne!(crafted, hash);
    assert!(!bh.verify("secret", &crafted));
}

#[test]
fn a_bcrypt_hash_at_runiques_cost_verifies_one_asking_for_more_is_refused() {
    let bh = BaseHash::new();
    let hash = bh.hash("secret", &Manual::Bcrypt).unwrap();
    assert!(bh.verify("secret", &hash));
    // Coût 31 : 2^31 tours, des heures pour une seule vérification.
    let crafted = format!("$2b$31${}", &hash[7..]);
    assert!(!bh.verify("secret", &crafted));
}
