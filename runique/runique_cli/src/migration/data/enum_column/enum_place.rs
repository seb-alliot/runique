/// A column an enum is used by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumPlace {
    pub table: String,
    pub column: String,
}
