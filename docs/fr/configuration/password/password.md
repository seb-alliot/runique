# Configuration des mots de passe

[← Builder](/docs/fr/configuration/builder)

---

`PasswordConfig` configure la stratégie de hachage et de vérification des mots de passe pour toute l'application. Elle s'initialise **une seule fois** au démarrage via `password_init()`.

## Initialisation dans `main.rs`

```rust
use runique::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Argon2 automatique (défaut recommandé)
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

> **Ordre d'appel.** `password_init` ne compte qu'**une fois** : le premier appel gagne, les suivants sont ignorés (journalisés seulement avec le log `auth.password_init`). Appelez-le **en tout premier** dans `main`, avant `build()` et avant tout `hash()` / `verify()` :
>
> - un `hash()` ou un `verify()` appelé avant fige la configuration par défaut (`auto`) ;
> - `build()` appelle lui-même `password_init(config.password)` : un appel fait **après** `build()` est ignoré.

> Si `password_init()` n'est pas appelé, Argon2 est utilisé par défaut.

---

## Modes disponibles

### `Auto` : hachage automatique (recommandé)

Runique détecte si la valeur est déjà hachée et n'applique le hachage qu'une seule fois. L'algorithme est configurable.

```rust
// Argon2 par défaut
password_init(PasswordConfig::auto());

// Choisir l'algorithme
password_init(PasswordConfig::auto_with(Manual::Bcrypt));
password_init(PasswordConfig::auto_with(Manual::Scrypt));
```

Algorithmes supportés : `Manual::Argon2`, `Manual::Bcrypt`, `Manual::Scrypt`, ou le vôtre (`Manual::Custom`, voir plus bas).

**Règle sur le mot de passe tapé.** `pre_hash_hook` juge un mot de passe tapé avant qu'il soit haché ; son message d'erreur est montré au visiteur :

```rust
use std::sync::Arc;

password_init(PasswordConfig::Auto(AutoConfig {
    algorithm: Manual::Argon2,
    pre_hash_hook: Some(Arc::new(|p: &str| {
        if p.chars().count() < 12 { Err("12 caractères au moins".into()) } else { Ok(()) }
    })),
}));
```

Elle s'applique dans `finalize()` des formulaires et sur la page de reset intégrée, en mode `Auto` seulement. Un mot de passe généré par le framework (compte créé depuis l'admin) n'y passe pas. Si le hachage lui-même échoue, le visiteur voit un message générique ; l'erreur de l'algorithme reste dans le log `forms.finalize`.

**Changer d'algorithme.** Passer de l'un à l'autre parmi Argon2, bcrypt et scrypt (de scrypt à bcrypt, par exemple) ne bloque aucun compte :

- la vérification lit l'algorithme dans le hash stocké (`$argon2…`, `$2…`, `$scrypt$…`) : un ancien mot de passe se connecte toujours ;
- l'enregistrement hache toujours avec l'algorithme configuré : formulaires, reset, compte créé depuis l'admin ;
- en `Auto`, un ancien hash est refait avec l'algorithme configuré à la première connexion réussie de son compte (le seul moment où le mot de passe est connu en clair), sauf si le mot de passe a changé entre-temps (un reset pendant la connexion) : le nouveau reste ; en `Manual`, il reste tel quel jusqu'au prochain changement de mot de passe.

> **⚠️ Changer d'algorithme ouvre une fuite le temps de la transition.** Un nom inconnu est vérifié contre un hash fictif de l'algorithme configuré ; un compte encore dans l'ancien algorithme est vérifié dans le temps de cet ancien algorithme. Les écarts se mesurent de l'extérieur (en `--release` sur une machine de bureau : Argon2 ≈ 12 ms, bcrypt ≈ 170 ms, scrypt ≈ 280 ms) : jusqu'à leur première connexion réussie, ces comptes restent reconnaissables à leur temps de réponse, et leurs noms peuvent être devinés.
>
> Si vous changez d'algorithme, prévoyez un changement de mot de passe de tous les comptes déjà inscrits (par exemple en envoyant à chacun le lien de reset) : un compte dont le mot de passe est changé est haché avec le nouvel algorithme, et ne se distingue plus.

Passer à un algorithme personnel (`Manual::Custom`) ne bloque aucun compte non plus : un hash Argon2, bcrypt ou scrypt que votre `is_hash` ne reconnaît pas est toujours vérifié par Runique (voir plus bas).

### `Manual` : hachage explicite

Le hachage n'est **pas** appliqué automatiquement dans `finalize()`. C'est le développeur qui appelle `hash()` manuellement.

```rust
password_init(PasswordConfig::manual(Manual::Argon2));
```

> À utiliser si tu veux contrôler précisément quand et comment le mot de passe est haché.

> **Reset intégré et admin :** la route de reset intégrée (`with_password_reset`) hache elle-même le nouveau mot de passe avec la configuration de l'application, quel que soit le mode (`Auto`, `Manual` ou `Custom`). En mode `Delegated`, elle refuse le reset : aucun mot de passe local n'est écrit, et le lien reste utilisable. Un compte créé depuis l'admin reçoit un mot de passe aléatoire, haché de la même façon, puis un lien pour choisir le sien.
>
> Dans **vos propres** formulaires, en revanche, `finalize()` ne hache qu'en mode `Auto` : en `Manual` ou `Custom`, appelez `hash()` avant d'écrire en base.

### `Delegated` : authentification externe (OAuth / SSO)

Aucun mot de passe local n'est géré par Runique : `verify()` répond toujours `false`, `hash()` échoue, et le reset intégré est refusé.

> **Ce mode ne fournit pas encore l'authentification externe elle-même.** Les fournisseurs ci-dessous ne sont que des noms : Runique n'implémente aujourd'hui ni le flux OAuth (redirection, échange du code, lecture du profil), ni LDAP, ni SAML. `Delegated` sert à désactiver proprement les mots de passe locaux quand **votre application** gère la connexion par un autre moyen (une bibliothèque OAuth, un proxy d'authentification), puis ouvre la session avec `login(&request.session, &user, None, false)` une fois l'utilisateur identifié. L'intégration complète d'un fournisseur est une évolution prévue.

```rust
use runique::prelude::*;
use runique::security::password::External;

password_init(PasswordConfig::Delegated(External::GoogleOAuth));
password_init(PasswordConfig::Delegated(External::Microsoft));
password_init(PasswordConfig::Delegated(External::Ldap("ldap://...".to_string())));
```

Fournisseurs disponibles : `GoogleOAuth`, `Microsoft`, `Apple`, `Ldap(url)`, `Saml(url)`, `Custom { name, authorize_url, token_url }`.

### `Custom` : handler personnalisé

Implémente le trait `PasswordHandler` pour brancher ta propre logique de hachage/vérification.

```rust
use runique::prelude::{PasswordConfig, password_init};
use runique::security::password::PasswordHandler;

#[derive(Clone)] // requis : PasswordHandler est cloné avec la config
struct MyHasher;

impl PasswordHandler for MyHasher {
    fn name(&self) -> &str { "my_hasher" }
    fn create_field(&self, name: &str) -> Box<dyn runique::forms::FormField> {
        Box::new(runique::forms::fields::text::TextField::password(name))
    }
    fn validate_input(&self, input: &str) -> Result<(), String> {
        if input.len() < 8 { Err("Trop court".into()) } else { Ok(()) }
    }
    fn transform(&self, input: &str) -> Result<String, String> {
        mon_algo::hash(input).map_err(|e| e.to_string())
    }
    fn verify(&self, input: &str, stored: &str) -> bool {
        // La comparaison doit se faire en temps constant (la fonction de
        // vérification de l'algorithme, ou `ct_eq`), jamais avec `==`.
        mon_algo::verify(input, stored)
    }
}

password_init(PasswordConfig::custom(MyHasher));
```

`verify` reçoit aussi des valeurs qui ne viennent pas de `transform` : un hachage d'un autre algorithme déjà en base, une valeur abîmée, ou le hachage fictif d'un nom inconnu. Il doit alors rendre `false` sans paniquer, et en autant de temps que pour un mauvais mot de passe.

**Nom inconnu à la connexion.** Pour qu'un nom inconnu soit refusé en autant de temps qu'un vrai compte, la connexion le vérifie contre un hachage fictif, fait une seule fois. Par défaut, `dummy_hash()` le fait par votre `transform` ; redéfinissez-la pour fournir le vôtre. Le handler a aussi `is_hash(valeur)` : ce qu'il reconnaît comme une de ses valeurs stockées, gardée telle quelle quand le code la pose (`add_value`). Par défaut, les préfixes d'Argon2, bcrypt et scrypt : tant que vous ne le redéfinissez pas, une valeur de votre handler posée par `add_value` n'est pas écrite.

### `Manual::Custom` : algorithme personnel

Pour garder les modes `Auto` ou `Manual` avec votre propre algorithme, implémentez le trait `PasswordHasher`. Argon2, bcrypt et scrypt passent par ce même trait : le hachage, la vérification, la reconnaissance d'un hash et le hachage fictif de la connexion suivent toujours l'algorithme configuré.

```rust
use runique::security::password::{Manual, PasswordConfig, PasswordHasher, password_init};

#[derive(Debug, Clone)]
struct MonAlgo;

impl PasswordHasher for MonAlgo {
    fn hash(&self, password: &str) -> Result<String, String> {
        mon_algo::hash(password).map_err(|e| e.to_string())
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        // `false` sans paniquer sur une valeur qui n'est pas de vous, en
        // autant de temps que pour un mauvais mot de passe ; comparaison
        // en temps constant.
        mon_algo::verify(password, hash)
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("monalgo$")
    }
    fn algorithm_name(&self) -> &str { "monalgo" }
}

password_init(PasswordConfig::auto_with(Manual::Custom(Box::new(MonAlgo))));
```

- `verify` reçoit les valeurs que votre `is_hash` reconnaît, et toute valeur qui n'est pas un hash Argon2, bcrypt ou scrypt. Un hash Argon2, bcrypt ou scrypt que votre `is_hash` ne reconnaît pas reste vérifié par Runique : les comptes déjà inscrits se connectent toujours, et en `Auto` leur hash est refait avec votre algorithme à leur première connexion réussie.
- `is_hash` dit si une valeur est un de vos hashs. Une valeur posée par le code (`add_value`) qui répond `true` est enregistrée telle quelle : ne répondez jamais `true` pour un mot de passe en clair. `is_hash` peut aussi recevoir une valeur venue d'une requête : il reste rapide et ne panique jamais. Un mot de passe tapé par le visiteur est toujours haché, même s'il ressemble à un de vos hashs.
- `dummy_hash()` a le même rôle que pour le handler, fait par défaut par votre `hash`.

---

## Utilisation dans le code

```rust
use runique::prelude::{hash, verify};

// Hacher un mot de passe (utilise la config globale)
let hashed = hash("mon_mdp")?;

// Vérifier un mot de passe contre un hash stocké
let ok = verify("mon_mdp", &user.password);
```

Ces fonctions utilisent automatiquement la `PasswordConfig` initialisée au démarrage.

Un mot de passe vide n'est jamais haché : `hash("")` est refusé dans tous les modes, hasheur personnalisé compris.

---

## Dans les formulaires

Les champs `TextField::password()` sont hachés automatiquement dans `finalize()` en mode `Auto`. En mode `Manual` ou `Custom`, aucun hachage automatique n'a lieu : appelez `hash()` vous-même. Un champ marqué `.no_hash()` n'est jamais haché (un formulaire de connexion compare le mot de passe tel quel, avec `authenticate_user`).

En mode `Auto`, un mot de passe haché avec un autre algorithme que celui configuré est converti à la première connexion réussie.

Un champ mot de passe laissé vide n'est pas haché. Dans un formulaire d'édition (`PUT`, `PATCH`), il garde le hash enregistré : voir [l'exemple de formulaire](/docs/fr/formulaire/exemple).

Voir → [Types de champs : TextField](/docs/fr/formulaire/champs)

---

← [**Builder**](/docs/fr/configuration/builder)
