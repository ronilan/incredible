use incredible_website::ui::state::State;

#[test]
fn state_defaults_to_zero_clicks() {
    let state = State::default();
    assert_eq!(state.clicks, 0);
}
