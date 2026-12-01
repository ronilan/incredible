use incredible_website::ui::state::State;

#[test]
fn state_defaults_to_zero_clicks_and_big_logo() {
    let state = State::default();
    assert_eq!(state.clicks, 0);
    assert!(state.logo_big);
}
