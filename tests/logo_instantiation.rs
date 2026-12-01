mod common;
use common::*;

use incredible::*;

use incredible_website::ui::logo;

#[test]
fn logo_builds_with_its_handle() {
    init_tests();
    let logo = logo::build_logo(80);
    assert_eq!(logo.get_handle(), "logo");
}
