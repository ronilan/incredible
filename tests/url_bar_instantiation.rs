mod common;
use common::*;

use incredible::*;

use incredible_website::ui::url_bar;

#[test]
fn url_bar_sits_bottom_left_and_starts_empty() {
    init_tests();
    let bar = url_bar::build_url_bar();
    assert_eq!(bar.get_text(), "");
    assert_eq!(bar.get_x(), 0);
    assert_eq!(bar.get_y(), 23);
}
