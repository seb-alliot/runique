//! What is typed in the terminal when a command asks about a change.

/// "oui" to the destructive changes of a table: the list opens on "non", the
/// line below.
pub const YES: &str = "\x1b[A\r";
/// "non": the table is set aside for this run.
pub const NO: &str = "\r";
/// The first choice of a list, already selected: give the rows a value.
pub const GIVE_A_VALUE: &str = "\r";
/// The second choice: set the table aside, or stop a `down`.
pub const GIVE_NONE: &str = "\x1b[B\r";
pub const ENTER: &str = "\r";
pub const BACKSPACE: &str = "\x7f";
const DOWN_ARROW: &str = "\x1b[B";
const CTRL_C: &str = "\x03";

/// The value typed for rows left without one.
#[derive(Clone, Copy)]
pub enum Typed {
    /// Table, column, value.
    Column(&'static str, &'static str, &'static str),
    /// Enum, value that leaves it, value its rows take.
    EnumRows(&'static str, &'static str, &'static str),
}

impl Typed {
    /// The question it answers, as [`Answers::asked`] notes it.
    pub fn question(&self) -> String {
        match self {
            Self::Column(table, column, _) => format!("{table}.{column}"),
            Self::EnumRows(name, value, _) => format!("{}={value}", name.to_lowercase()),
        }
    }

    fn value(&self) -> &'static str {
        match self {
            Self::Column(_, _, value) | Self::EnumRows(_, _, value) => value,
        }
    }
}

/// Answers the questions of one command, and notes them.
pub struct Answers {
    destructive: &'static str,
    typed: Vec<Typed>,
    /// `table` for its destructive changes, `table.column` for a column to
    /// fill, `enum=value` for the rows of a value that leaves.
    pub asked: Vec<String>,
}

impl Answers {
    /// `destructive` is [`YES`] or [`NO`].
    pub fn new(destructive: &'static str, typed: &[Typed]) -> Self {
        Self {
            destructive,
            typed: typed.to_vec(),
            asked: Vec::new(),
        }
    }

    /// The keys for `question`, given what the screen shows since the last
    /// answer; `None` while the screen isn't complete. A question nothing was
    /// planned for stops the command.
    pub fn reply(&mut self, question: &str, shown: &str) -> Option<String> {
        if question.contains("Les appliquer ?") {
            let (before, _) = shown.rsplit_once("`, changements destructifs")?;
            let (_, table) = before.rsplit_once('`')?;
            self.asked.push(table.to_string());
            return Some(self.destructive.to_string());
        }
        if question.contains("Valeur de «") {
            return Some(match self.planned() {
                Some(typed) => format!("{}{ENTER}", typed.value()),
                None => CTRL_C.to_string(),
            });
        }
        if question.contains(": la colonne ") {
            let table = between(question, "`", "`")?;
            let column = between(question, "« ", " »")?;
            self.asked.push(format!("{table}.{column}"));
            return Some(match self.planned() {
                Some(_) => GIVE_A_VALUE.to_string(),
                None => CTRL_C.to_string(),
            });
        }
        if question.contains("des lignes portent la valeur") {
            let choices = choices(shown.rsplit_once(question)?.1);
            if !choices.last()?.starts_with("Arrêter") {
                return None;
            }
            let name = between(question, "`", "`")?.to_lowercase();
            let value = between(question, "« ", " »")?;
            self.asked.push(format!("{name}={value}"));
            let taken = self.planned().map(|typed| typed.value());
            return Some(
                match choices.iter().position(|choice| Some(*choice) == taken) {
                    Some(at) => format!("{}{ENTER}", DOWN_ARROW.repeat(at)),
                    None => CTRL_C.to_string(),
                },
            );
        }
        self.asked.push(format!("unknown question: {question}"));
        Some(CTRL_C.to_string())
    }

    /// The answer planned for the last question noted.
    fn planned(&self) -> Option<Typed> {
        let last = self.asked.last()?;
        self.typed
            .iter()
            .find(|typed| typed.question() == *last)
            .copied()
    }
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let (_, after) = text.split_once(open)?;
    Some(after.split_once(close)?.0)
}

fn choices(list: &str) -> Vec<&str> {
    list.lines()
        .map(|line| line.trim_start_matches([' ', '❯']).trim())
        .filter(|line| !line.is_empty())
        .collect()
}
