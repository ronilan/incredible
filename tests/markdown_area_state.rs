mod common;
use common::*;

use incredible::*;
use incredible_website::ui::markdown_area;
use incredible_website::ui::state::State;

#[test]
fn resize_across_80_cols_toggles_the_logo() {
    init_tests();
    let area = markdown_area::build_markdown_area();
    let mut state = State::default();

    area.trigger_on_window(&mut state, &resize(100, 24));
    assert!(state.logo_big);

    area.trigger_on_window(&mut state, &resize(50, 24));
    assert!(!state.logo_big);
}
