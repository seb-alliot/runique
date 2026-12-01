use super::*;

impl Stages {
    /// The files of `stage`, to add to.
    pub(crate) fn files_of(&mut self, stage: Stage) -> &mut Plan {
        self.files.entry(Order::of(stage)).or_default()
    }
}
