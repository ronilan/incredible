mod common;
use common::*;

use incredible::*;
use incredible_website::ui::moose_clicker;
use incredible_website::ui::state::State;

#[test]
fn click_increments_the_counter() {
    init_tests();
    let clicker = moose_clicker::build_moose_clicker();
    let mut state = State::default();

    clicker.trigger_on_mouse(&mut state, &mouse(Mouse::Click, 0, 0));
    assert_eq!(state.clicks, 1);
}

#[test]
fn state_change_relabels_the_text() {
    init_tests();
    let clicker = moose_clicker::build_moose_clicker();
    let mut state = State::default();
    state.clicks = 5;

    clicker.trigger_on_state(&state, &state_event());
    assert_eq!(clicker.get_text(), "🫎: 5");
}
