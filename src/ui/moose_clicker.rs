use incredible::*;
use incredible_elements::Text;

use crate::ui::state::State;

pub fn build_moose_clicker() -> Text<State> {
    let moose_clicker: Text<State> = Text::default();

    moose_clicker.handle("moose_clicker").text("🫎: 0");

    moose_clicker
        .on_mouse(|_el, state, event| {
            if event.mouse == Mouse::Click {
                state.clicks += 1;
            }
        })
        .on_state(|el, state, _event| {
            el.text(&format!("🫎: {}", state.clicks));
            el.draw();
        });

    moose_clicker
}
