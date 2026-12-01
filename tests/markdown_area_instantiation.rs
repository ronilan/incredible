mod common;
use common::*;

use incredible_website::ui::markdown_area;

#[test]
fn scroll_window_builds_empty_markdown_area() {
    init_tests();
    let area = markdown_area::build_markdown_area();
    assert_eq!(area.get_markdown(), "");
}
