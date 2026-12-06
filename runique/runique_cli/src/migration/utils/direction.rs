/// Which way a migration goes: its `up`, or its `down`.
#[derive(Clone, Copy)]
pub(crate) enum Direction {
    Up,
    Down,
}
