//! Each question of the wizard, and the answers it accepts.
use runique_i18n::{t, tf};

use super::{
    password_rule::superuser_password_weakness, prompter::Prompter, superuser_row::taken,
    superuser_wizard::WizardState,
};
use crate::{table_runique::user::Column, utils::aliases::ADb};

// ─── Types ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub(super) enum AlgoChoice {
    Argon2,
    Bcrypt,
    Scrypt,
    Custom(String),
}

impl AlgoChoice {
    pub(super) fn label(&self) -> String {
        match self {
            Self::Argon2 => "Argon2".to_string(),
            Self::Bcrypt => "Bcrypt".to_string(),
            Self::Scrypt => "Scrypt".to_string(),
            Self::Custom(path) => tf(
                runique_i18n::keys::cli::superuser::label::ALGO_CUSTOM_WITH_PATH,
                &[path],
            ),
        }
    }
}

pub(super) enum ReviewAction {
    Confirm,
    ChangeAlgo,
    Back,
}

// ─── Steps ────────────────────────────────────────────────────────────────────

pub(super) fn step_algorithm(prompter: &mut dyn Prompter) -> Option<AlgoChoice> {
    let items = vec![
        t(runique_i18n::keys::cli::superuser::label::ALGO_ARGON2).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_BCRYPT).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_SCRYPT).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_CUSTOM).to_string(),
    ];

    let selection = prompter.select(
        &t(runique_i18n::keys::cli::superuser::label::ALGO_PROMPT),
        &items,
        0,
    )?;

    match selection {
        0 => Some(AlgoChoice::Argon2),
        1 => Some(AlgoChoice::Bcrypt),
        2 => Some(AlgoChoice::Scrypt),
        3 => {
            let path =
                prompter.text(&t(runique_i18n::keys::cli::superuser::label::PROVIDER_PATH))?;
            if path.trim().is_empty() {
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::superuser::error::INVALID_PATH)
                );
                None
            } else {
                Some(AlgoChoice::Custom(path))
            }
        }
        _ => None,
    }
}

pub(super) async fn step_username(db: &ADb, prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let input = prompter.text(&t(
            runique_i18n::keys::cli::superuser::label::USERNAME_PROMPT,
        ))?;

        let Some(input) = clean_username(&input) else {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::USERNAME_EMPTY)
            );
            continue;
        };

        if taken(db, Column::Username, &input).await {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::USERNAME_TAKEN)
            );
            continue;
        }
        return Some(input);
    }
}

pub(super) async fn step_email(db: &ADb, prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let input = prompter.text(&t(runique_i18n::keys::cli::superuser::label::EMAIL_PROMPT))?;

        let Some(input) = clean_email(&input) else {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::EMAIL_INVALID)
            );
            continue;
        };

        if taken(db, Column::Email, &input).await {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::EMAIL_TAKEN)
            );
            continue;
        }
        return Some(input);
    }
}

/// The username as stored: trimmed, `None` when nothing is left.
pub(super) fn clean_username(input: &str) -> Option<String> {
    let input = input.trim();
    (!input.is_empty()).then(|| input.to_string())
}

/// The email as stored: trimmed and lowercased, `None` unless it is an email
/// by the same rule as the forms' `EmailField` (`validator`).
pub(super) fn clean_email(input: &str) -> Option<String> {
    use validator::ValidateEmail;
    let input = input.trim().to_lowercase();
    input.validate_email().then_some(input)
}

pub(super) fn step_password(prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let pass1 = prompter.password(&t(
            runique_i18n::keys::cli::superuser::label::PASSWORD_PROMPT,
        ))?;

        if let Some(key) = superuser_password_weakness(&pass1) {
            println!("{}", t(key));
            continue;
        }

        let pass2 = prompter.password(&t(
            runique_i18n::keys::cli::superuser::label::CONFIRM_PROMPT,
        ))?;

        if pass1 != pass2 {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::PASSWORD_MISMATCH)
            );
            continue;
        }

        return Some(pass1);
    }
}

pub(super) fn step_review(state: &WizardState, prompter: &mut dyn Prompter) -> ReviewAction {
    let algo = state.algorithm.as_ref().unwrap();
    let username = state.username.as_deref().unwrap();
    let email = state.email.as_deref().unwrap();

    println!("\n──────────────────────────────────");
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_ALGO,
            &[&algo.label()]
        )
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_USERNAME,
            &[&username]
        )
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_EMAIL,
            &[&email]
        )
    );
    println!(
        "{}",
        t(runique_i18n::keys::cli::superuser::info::REVIEW_PASSWORD)
    );
    println!("──────────────────────────────────");

    let items = vec![
        t(runique_i18n::keys::cli::superuser::label::CONFIRM_CREATE).to_string(),
        t(runique_i18n::keys::cli::superuser::label::CHANGE_ALGO).to_string(),
        t(runique_i18n::keys::cli::superuser::label::MODIFY_PASSWORD).to_string(),
    ];

    match prompter.select(
        &t(runique_i18n::keys::cli::superuser::info::REVIEW_ACTION),
        &items,
        0,
    ) {
        Some(0) => ReviewAction::Confirm,
        Some(1) => ReviewAction::ChangeAlgo,
        Some(2) => ReviewAction::Back,
        // Left without an answer: back to the password, never a creation.
        _ => ReviewAction::Back,
    }
}

#[cfg(test)]
mod algorithm_step_tests {
    use super::{AlgoChoice, step_algorithm};
    use crate::create_superuser::prompter::scripted::{
        self,
        Answer::{Nothing, Select as Choose, Text},
        Scripted,
    };

    fn ask(answers: impl IntoIterator<Item = scripted::Answer>) -> Option<AlgoChoice> {
        step_algorithm(&mut Scripted::new(answers))
    }

    #[test]
    fn each_listed_algorithm_is_the_one_chosen() {
        assert!(matches!(ask([Choose(0)]), Some(AlgoChoice::Argon2)));
        assert!(matches!(ask([Choose(1)]), Some(AlgoChoice::Bcrypt)));
        assert!(matches!(ask([Choose(2)]), Some(AlgoChoice::Scrypt)));
    }

    #[test]
    fn a_custom_provider_keeps_its_path_and_a_blank_one_is_refused() {
        match ask([Choose(3), Text("/opt/hash-provider")]) {
            Some(AlgoChoice::Custom(path)) => assert_eq!(path, "/opt/hash-provider"),
            other => panic!("{other:?}"),
        }
        assert!(ask([Choose(3), Text("   ")]).is_none());
        assert!(ask([Choose(3), Text("")]).is_none());
        assert!(ask([Choose(3), Nothing]).is_none());
    }

    #[test]
    fn no_answer_is_no_algorithm() {
        assert!(ask([Nothing]).is_none());
    }
}
