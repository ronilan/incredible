use incredible::*;
use incredible_elements::{App, Label, Link};
use incredible_elements_extra::MarkdownRelativeLink;

use crate::ui::state::State;

pub fn build_url_bar() -> Label<State> {
    let url_bar: Label<State> = Label::default();
    url_bar
        .handle("url_bar")
        .style_handle("UrlBar")
        .focused(false)
        .x(0)
        .y(Platform::rows().saturating_sub(1) as isize);

    url_bar.on_window(|el, _state, event| {
        if event.window == Window::Resize {
            el.y(Platform::rows().saturating_sub(1) as isize);
        }
        el.draw();
    });

    url_bar
}

pub fn update_url_bar(el: &App<State>) {
    let mut url = String::new();
    for link in el.elements.dcot::<Link<State>>() {
        if link.status.hovered.get() {
            url = link.get_url();
        }
    }
    for rel in el.elements.dcot::<MarkdownRelativeLink<State>>() {
        if rel.status.hovered.get() {
            url = rel.get_path();
        }
    }
    if let Some(bar) = el
        .elements
        .cot_w::<Label<State>, _>(|l| l.get_handle() == "url_bar")
        .first()
    {
        bar.text(&url);
    }
}