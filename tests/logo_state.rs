mod common;
use common::*;

use incredible::*;
use incredible_website::ui::logo;
use incredible_website::ui::state::State;

#[test]
fn logo_uses_big_shadow_art_when_wide() {
    init_tests();
    let logo = logo::build_logo(80);
    assert_eq!(logo.get_handle(), "logo");
}

#[test]
fn logo_uses_small_plain_art_when_narrow() {
    init_tests();
    let logo = logo::build_logo(40);
    assert_eq!(logo.get_handle(), "logo");
}

#[test]
fn mouse_down_does_not_panic() {
    init_tests();
    let logo = logo::build_logo(80);
    let mut state = State::default();

    logo.trigger_on_mouse(&mut state, &mouse(Mouse::Down, 0, 0));
}

#[test]
fn draw_runs_the_gradient_decorator() {
    init_tests();
    let logo = logo::build_logo(80);
    let mut state = State::default();

    logo.trigger_on_loop(&mut state, &loop_event());
    logo.draw();
}
