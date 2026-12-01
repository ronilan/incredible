mod common;
use common::*;

use incredible_website::ui::loader;

#[test]
fn loader_builds_without_panicking() {
    init_tests();
    let _loader = loader::build_loader();
}
