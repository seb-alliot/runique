/// The value the rows take in a column that becomes required without a
/// default.
#[derive(Debug, Clone, PartialEq)]
pub enum Fill {
    /// Given by the developer to `makemigrations`, as the Rust expression the
    /// migration writes.
    Given(String),
    /// Asked by `migration down`, when it brings the column back and rows
    /// need it.
    AskedByDown,
}
