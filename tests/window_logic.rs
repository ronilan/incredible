use incredible_website::ui::layout;

#[test]
fn scroll_window_size_is_identity() {
    assert_eq!(layout::scroll_window_size(80, 24), (80, 24));
    assert_eq!(layout::scroll_window_size(10, 5), (10, 5));
}
