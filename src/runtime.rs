use crate::platform;
use crate::ui::{app, state};

pub fn run() -> incredible::tui::DeferredValue<state::State> {
    platform::init();

    app::build().run(state::State::default())
}
