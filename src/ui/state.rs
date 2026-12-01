#[derive(Clone, PartialEq)]
pub struct State {
    pub clicks: usize,
    pub logo_big: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clicks: 0,
            logo_big: true,
        }
    }
}
