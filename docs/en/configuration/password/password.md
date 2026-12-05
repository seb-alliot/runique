# Password configuration

[← Builder](/docs/en/configuration/builder)

---

`PasswordConfig` defines the hashing and verification strategy for the entire application. It is initialized **once** at startup via `password_init()`.

## Initialization in `main.rs`

```rust
use runique::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Argon2 automatic mode (recommended default)
    password_init(PasswordConfig::auto());

    let config = RuniqueConfig::from_env();

    RuniqueApp::builder(config)
        // ...
        .build()
        .await?
        .run()
        .await?;
    Ok(())
}
```

> **Call order.** `password_init` only counts **once**: the first call wins, later ones are ignored (logged only with the `auth.password_init` log). Call it **first** in `main`, before `build()` and before any `hash()` / `verify()`:
>
> - a `hash()` or `verify()` called earlier freezes the default configuration (`auto`);
> - `build()` itself calls `password_init(config.password)`: a call made **after** `build()` is ignored.

> If `password_init()` is not called, Argon2 is used by default.

---

## Available modes

### `Auto` — Automatic hashing (recommended)

Runique detects whether a value is already hashed and only hashes it once. The algorithm is configurable.

```rust
// Argon2 by default
password_init(PasswordConfig::auto());

// Choose the algorithm
password_init(PasswordConfig::auto_with(Manual::Bcrypt));
password_init(PasswordConfig::auto_with(Manual::Scrypt));
```

Supported algorithms: `Manual::Argon2`, `Manual::Bcrypt`, `Manual::Scrypt`, or your own (`Manual::Custom`, see below).

**Rule on the typed password.** `pre_hash_hook` judges a typed password before it is hashed; its error message is shown to the visitor:

```rust
use std::sync::Arc;

password_init(PasswordConfig::Auto(AutoConfig {
    algorithm: Manual::Argon2,
    pre_hash_hook: Some(Arc::new(|p: &str| {
        if p.chars().count() < 12 { Err("at least 12 characters".into()) } else { Ok(()) }
    })),
}));
```

It applies in the forms' `finalize()` and on the built-in reset page, in `Auto` mode only. A password the framework generates (an account created from the admin) doesn't go through it. If the hashing itself fails, the visitor sees a plain message; the algorithm's error stays in the `forms.finalize` log.

**Changing algorithm.** Moving from one to another among Argon2, bcrypt and scrypt (from scrypt to bcrypt, for instance) locks no account out:

- verification reads the algorithm from the stored hash (`$argon2…`, `$2…`, `$scrypt$…`): an old password still signs in;
- saving always hashes with the configured algorithm: forms, reset, account created from the admin;
- in `Auto`, an old hash is redone with the configured algorithm at its account's first successful sign-in (the only moment the password is known in plaintext), unless the password changed meanwhile (a reset during the sign-in): the new one stays; in `Manual`, it stays as is until the password is next changed.

> **⚠️ Changing algorithm opens a leak for the time of the transition.** An unknown name is checked against a dummy hash of the configured algorithm; an account still in the old algorithm is checked in that old algorithm's time. The gaps can be measured from outside (in `--release` on a desktop machine: Argon2 ≈ 12 ms, bcrypt ≈ 170 ms, scrypt ≈ 280 ms): until their first successful sign-in, these accounts stay recognizable by their response time, and their names can be guessed.
>
> If you change algorithm, plan a password change for every account already registered (for instance by sending each one the reset link): an account whose password is changed is hashed with the new algorithm, and no longer stands apart.

Moving to a custom algorithm (`Manual::Custom`) locks no account either: an Argon2, bcrypt or scrypt hash your `is_hash` doesn't recognize is still verified by Runique (see below).

### `Manual` — Explicit hashing

Hashing is **not** applied automatically in `finalize()`. The developer calls `hash()` manually.

```rust
password_init(PasswordConfig::manual(Manual::Argon2));
```

> Use this when you need precise control over when and how the password is hashed.

> **Built-in reset and admin:** the built-in reset route (`with_password_reset`) hashes the new password itself with the app's configuration, whatever the mode (`Auto`, `Manual` or `Custom`). In `Delegated` mode, it refuses the reset: no local password is written, and the link stays usable. An account created from the admin gets a random password, hashed the same way, then a link to choose its own.
>
> In **your own** forms, however, `finalize()` only hashes in `Auto` mode: in `Manual` or `Custom`, call `hash()` before writing to the database.

### `Delegated` — External authentication (OAuth / SSO)

No local password is managed by Runique: `verify()` always answers `false`, `hash()` fails, and the built-in reset is refused.

> **This mode doesn't provide the external authentication itself yet.** The providers below are only names: Runique implements today neither the OAuth flow (redirect, code exchange, profile reading), nor LDAP, nor SAML. `Delegated` is there to switch local passwords off cleanly when **your app** handles sign-in by other means (an OAuth library, an authentication proxy), then opens the session with `login(&request.session, &user, None, false)` once the user is identified. Full provider integration is a planned evolution.

```rust
use runique::prelude::*;
use runique::security::password::External;

password_init(PasswordConfig::Delegated(External::GoogleOAuth));
password_init(PasswordConfig::Delegated(External::Microsoft));
password_init(PasswordConfig::Delegated(External::Ldap("ldap://...".to_string())));
```

Available providers: `GoogleOAuth`, `Microsoft`, `Apple`, `Ldap(url)`, `Saml(url)`, `Custom { name, authorize_url, token_url }`.

### `Custom` — Custom handler

Implement the `PasswordHandler` trait to plug in your own hashing/verification logic.

```rust
use runique::prelude::{PasswordConfig, password_init};
use runique::security::password::PasswordHandler;

#[derive(Clone)] // required: PasswordHandler is cloned with the config
struct MyHasher;

impl PasswordHandler for MyHasher {
    fn name(&self) -> &str { "my_hasher" }
    fn create_field(&self, name: &str) -> Box<dyn runique::forms::FormField> {
        Box::new(runique::forms::fields::text::TextField::password(name))
    }
    fn validate_input(&self, input: &str) -> Result<(), String> {
        if input.len() < 8 { Err("Too short".into()) } else { Ok(()) }
    }
    fn transform(&self, input: &str) -> Result<String, String> {
        my_algo::hash(input).map_err(|e| e.to_string())
    }
    fn verify(&self, input: &str, stored: &str) -> bool {
        // The comparison must run in constant time (the algorithm's own
        // verify function, or `ct_eq`), never with `==`.
        my_algo::verify(input, stored)
    }
}

password_init(PasswordConfig::custom(MyHasher));
```

`verify` also receives values that don't come from `transform`: a hash of another algorithm already in the database, a damaged value, or the dummy hash of an unknown name. It must then return `false` without panicking, and in as much time as for a wrong password.

**Unknown name at sign-in.** So that an unknown name is refused in as much time as a real account, the sign-in checks it against a dummy hash, made once. By default, `dummy_hash()` makes it with your `transform`; override it to provide your own. The handler also has `is_hash(value)`: what it recognizes as one of its stored values, kept as is when the code sets it (`add_value`). By default, the Argon2, bcrypt and scrypt prefixes: until you override it, a value of your handler set by `add_value` is not written.

### `Manual::Custom` — Custom algorithm

To keep the `Auto` or `Manual` modes with your own algorithm, implement the `PasswordHasher` trait. Argon2, bcrypt and scrypt go through this same trait: hashing, verification, recognizing a hash and the sign-in's dummy hash always follow the configured algorithm.

```rust
use runique::security::password::{Manual, PasswordConfig, PasswordHasher, password_init};

#[derive(Debug, Clone)]
struct MyAlgo;

impl PasswordHasher for MyAlgo {
    fn hash(&self, password: &str) -> Result<String, String> {
        my_algo::hash(password).map_err(|e| e.to_string())
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        // `false` without panicking on a value that isn't yours, in as
        // much time as for a wrong password; comparing in constant time.
        my_algo::verify(password, hash)
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("myalgo$")
    }
    fn algorithm_name(&self) -> &str { "myalgo" }
}

password_init(PasswordConfig::auto_with(Manual::Custom(Box::new(MyAlgo))));
```

- `verify` receives the values your `is_hash` recognizes, and any value that isn't an Argon2, bcrypt or scrypt hash. An Argon2, bcrypt or scrypt hash your `is_hash` doesn't recognize is still verified by Runique: the accounts already registered still sign in, and in `Auto` their hash is redone with your algorithm at their first successful sign-in.
- `is_hash` tells whether a value is one of your hashes. A value set by the code (`add_value`) that answers `true` is stored as is: never answer `true` for a plaintext password. `is_hash` may also receive a value from a request: it stays cheap and never panics. A password typed by the visitor is always hashed, even when it looks like one of your hashes.
- `dummy_hash()` plays the same part as for the handler, made by default with your `hash`.

---

## Usage in code

```rust
use runique::prelude::{hash, verify};

// Hash a password (uses the global config)
let hashed = hash("my_password")?;

// Verify a password against a stored hash
let ok = verify("my_password", &user.password);
```

These functions automatically use the `PasswordConfig` initialized at startup.

An empty password is never hashed: `hash("")` is refused in every mode, a custom hasher included.

---

## In forms

`TextField::password()` fields are automatically hashed in `finalize()` in `Auto` mode. In `Manual` or `Custom` mode, no automatic hashing occurs: call `hash()` yourself. A field marked `.no_hash()` is never hashed (a sign-in form compares the password as typed, with `authenticate_user`).

In `Auto` mode, a password hashed with another algorithm than the configured one is moved to it on the first successful sign-in.

A password field left empty is not hashed. In an edit form (`PUT`, `PATCH`), it keeps the stored hash: see [the form example](/docs/en/formulaire/example).

See → [Field types — TextField](/docs/en/formulaire/fields)

---

← [**Builder**](/docs/en/configuration/builder)
