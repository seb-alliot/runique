/// A name that changes: the former one and the new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameChange {
    pub from: String,
    pub to: String,
}
