use incredible::*;
use incredible_elements::App;

use crate::ui::state::State;
use crate::ui::{loader, scroll_window, theme, url_bar};

pub(crate) fn build() -> App<State> {
    let app = App::default();
    app.title("Incredible")
        .exit_combination(Some(KeyCombination::new(Key::Escape, &[])))
        .showed(false);

    app.on_window(|el, _state, event| {
        if event.window == Window::Resize && event.loop_count == 0 {
            el.showed(true);
        }
        el.draw();
    });

    app.on_mouse(|el, _state, event| {
        if event.mouse == Mouse::Move {
            url_bar::update_url_bar(el);
            el.draw();
        }
    });

    let scroll_window = scroll_window::build_scroll_window();
    let loader = loader::build_loader();
    let url_bar = url_bar::build_url_bar();

    app.add(loader);
    app.add(scroll_window);
    app.add(url_bar);

    theme::build_theme();

    app
}
