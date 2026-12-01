mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_elements::{App, Label, Link};
use incredible_elements_extra::MarkdownRelativeLink;
use incredible_website::ui::state::State;
use incredible_website::ui::url_bar;

fn bar_in(app: &App<State>) -> Rc<Label<State>> {
    app.elements
        .cot_w::<Label<State>, _>(|l| l.get_handle() == "url_bar")
        .first()
        .unwrap()
        .clone()
}

#[test]
fn resize_repositions_to_the_bottom_row() {
    init_tests();
    let bar = url_bar::build_url_bar();
    let mut state = State::default();

    bar.trigger_on_window(&mut state, &resize(80, 30));
    assert_eq!(bar.get_y(), 29);
}

#[test]
fn hovered_external_link_shows_its_url() {
    init_tests();
    let app = App::default();
    let link = Link::default();
    link.url("https://example.com");
    link.status.hovered.set(true);

    app.add(url_bar::build_url_bar());
    app.add(link);

    url_bar::update_url_bar(&app);
    assert_eq!(bar_in(&app).get_text(), "https://example.com");
}

#[test]
fn hovered_relative_link_shows_its_path() {
    init_tests();
    let app = App::default();
    let rel = MarkdownRelativeLink::default();
    rel.path("./blog/post.md");
    rel.status.hovered.set(true);

    app.add(url_bar::build_url_bar());
    app.add(rel);

    url_bar::update_url_bar(&app);
    assert_eq!(bar_in(&app).get_text(), "./blog/post.md");
}

#[test]
fn no_hovered_link_clears_the_bar() {
    init_tests();
    let app = App::default();
    let link = Link::default();
    link.url("https://example.com");

    app.add(url_bar::build_url_bar());
    app.add(link);

    url_bar::update_url_bar(&app);
    assert_eq!(bar_in(&app).get_text(), "");
}
