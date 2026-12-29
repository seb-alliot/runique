/// A couple of a variant of the data builder (`Create`, `Rename`, `Update`,
/// `Delete`), by the table it sits in.
pub trait Couple {
    /// The table the couple is inside: the table of a column, a key or an
    /// index; none for a table itself, created, renamed or dropped, and for
    /// an enum.
    fn table(&self) -> Option<&str>;

    /// True when the couple is inside the table `table`: one of its
    /// columns, keys or indexes. The table itself is not looked at.
    fn in_table(&self, table: &str) -> bool {
        self.table() == Some(table)
    }
}
