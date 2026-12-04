use anyhow::Result;

use crate::migration::builder_data::read::validate::validate_files;

/// What `read` reads, once what it could not read is refused: `read` notes
/// each reason and goes on, then the first reason it noted stops the
/// command (`validate_files`).
pub(crate) fn read_or_refuse<T>(read: impl FnOnce(&mut Vec<anyhow::Error>) -> T) -> Result<T> {
    let mut unreadable = Vec::new();
    let found = read(&mut unreadable);
    validate_files(unreadable)?;
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_read_comes_back_unless_something_could_not_be() {
        assert_eq!(read_or_refuse(|_| 3).unwrap(), 3);
        let refused = read_or_refuse(|unreadable| {
            unreadable.push(anyhow::anyhow!("first"));
            unreadable.push(anyhow::anyhow!("second"));
            3
        });
        assert_eq!(refused.unwrap_err().to_string(), "first");
    }
}
