#[derive(Clone, PartialEq)]
pub struct State {
    pub clicks: usize,
}

impl Default for State {
    fn default() -> Self {
        Self { clicks: 0 }
    }
}
