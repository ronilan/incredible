mod common;
use common::*;

use incredible_website::ui::moose_clicker;

#[test]
fn moose_clicker_starts_at_zero() {
    init_tests();
    let clicker = moose_clicker::build_moose_clicker();
    assert_eq!(clicker.get_text(), "🫎: 0");
}
