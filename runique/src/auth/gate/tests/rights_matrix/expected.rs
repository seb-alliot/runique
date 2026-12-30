//! The rules as they are written in the documentation, on a mask: bit `i` is
//! the right `Crud::ALL[i]`.
use crate::auth::permissions::rights::Crud;

/// The number of table masks: seven rights, ticked or not.
pub(super) const MASKS: u8 = 128;
/// Every table right.
pub(super) const ALL: u8 = MASKS - 1;

/// The mask of these rights.
pub(super) fn mask(rights: &[Crud]) -> u8 {
    (0..7)
        .filter(|i| rights.contains(&Crud::ALL[*i as usize]))
        .fold(0, |mask, i| mask | 1 << i)
}

pub(super) fn has(held: u8, right: Crud) -> bool {
    held & mask(&[right]) != 0
}

/// Where the row stands for the account that acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Row {
    Own,
    Another,
    WithoutOwner,
    Missing,
}

/// A full right opens every row that exists, an `_own` right the account's.
pub(super) fn opens(held: u8, full: Crud, own: Crud, row: Row) -> bool {
    row != Row::Missing && (has(held, full) || (has(held, own) && row == Row::Own))
}

/// What of `asked` an admin holding `held` may give: the same right, or the
/// full one behind an `_own` right.
pub(super) fn capped(asked: u8, held: u8) -> u8 {
    let through_the_full = [
        (Crud::Read, Crud::ReadOwn),
        (Crud::Update, Crud::UpdateOwn),
        (Crud::Delete, Crud::DeleteOwn),
    ]
    .into_iter()
    .filter(|(full, _)| has(held, *full))
    .fold(0, |covered, (_, own)| covered | mask(&[own]));
    asked & (held | through_the_full)
}
