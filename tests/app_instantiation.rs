mod common;
use common::*;

use incredible::*;

use incredible_website::ui::app;

#[test]
fn app_builds_with_loader_scroll_window_and_url_bar() {
    init_tests();
    let app = app::build();
    assert_eq!(app.elements().len(), 3);
}
