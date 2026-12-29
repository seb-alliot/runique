//! Who answers the questions: the terminal, or a test.
use dialoguer::{Input, Password, Select, theme::ColorfulTheme};

// ─── Questions ────────────────────────────────────────────────────────────────

/// Who answers the wizard's questions: the developer in the terminal, or the
/// answers a test gives. `None` is no answer: the question left (Esc), or
/// nothing to read it from (no terminal).
pub(crate) trait Prompter {
    /// One of `items`, by its index.
    fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize>;
    /// A line of text.
    fn text(&mut self, prompt: &str) -> Option<String>;
    /// A password, not echoed.
    fn password(&mut self, prompt: &str) -> Option<String>;
}

/// The terminal the command runs in.
pub(crate) struct Terminal;

impl Prompter for Terminal {
    fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize> {
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .items(items)
            .default(default)
            .interact_opt()
            .ok()?
    }

    fn text(&mut self, prompt: &str) -> Option<String> {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact_text()
            .ok()
    }

    fn password(&mut self, prompt: &str) -> Option<String> {
        Password::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact()
            .ok()
    }
}

/// Answers given in advance, in order. A question the script didn't plan, or
/// of another kind than planned, fails the test with its prompt: the wizard
/// never waits on a terminal in a test.
#[cfg(test)]
pub(crate) mod scripted {
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex},
    };

    use super::Prompter;

    #[derive(Debug)]
    pub(crate) enum Answer {
        Select(usize),
        Text(&'static str),
        Password(&'static str),
        /// No answer (Esc, or no terminal), whatever the question.
        Nothing,
    }

    /// Clones share the script: the test keeps one to see what is left.
    #[derive(Clone)]
    pub(crate) struct Scripted {
        answers: Arc<Mutex<VecDeque<Answer>>>,
        asked: Arc<Mutex<Vec<String>>>,
    }

    impl Scripted {
        pub(crate) fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
            Self {
                answers: Arc::new(Mutex::new(answers.into_iter().collect())),
                asked: Arc::default(),
            }
        }

        /// The answers not used yet.
        pub(crate) fn left(&self) -> usize {
            self.answers.lock().unwrap().len()
        }

        /// The prompts of the questions asked, in order.
        pub(crate) fn asked(&self) -> Vec<String> {
            self.asked.lock().unwrap().clone()
        }

        fn next(&self, kind: &str, prompt: &str) -> Answer {
            self.asked.lock().unwrap().push(prompt.to_string());
            self.answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| panic!("unplanned {kind} question: {prompt}"))
        }
    }

    impl Prompter for Scripted {
        fn select(&mut self, prompt: &str, items: &[String], _: usize) -> Option<usize> {
            match self.next("select", prompt) {
                Answer::Select(index) => {
                    assert!(index < items.len(), "{prompt}: no choice {index}");
                    Some(index)
                }
                Answer::Nothing => None,
                other => panic!("{prompt}: a choice was asked, the script gives {other:?}"),
            }
        }

        fn text(&mut self, prompt: &str) -> Option<String> {
            match self.next("text", prompt) {
                Answer::Text(text) => Some(text.to_string()),
                Answer::Nothing => None,
                other => panic!("{prompt}: a text was asked, the script gives {other:?}"),
            }
        }

        fn password(&mut self, prompt: &str) -> Option<String> {
            match self.next("password", prompt) {
                Answer::Password(password) => Some(password.to_string()),
                Answer::Nothing => None,
                other => panic!("{prompt}: a password was asked, the script gives {other:?}"),
            }
        }
    }
}
