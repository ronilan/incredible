use crate::ui::{layout, logo, moose_clicker};
use incredible::*;
use incredible_elements_extra::MarkdownArea;

use crate::ui::state::State;

pub fn build_scroll_window() -> MarkdownArea<State> {
    let cols = Platform::columns();
    let (width, height) = layout::scroll_window_size(cols, Platform::rows());
    let scroll_window: MarkdownArea<State> = MarkdownArea::new();
    scroll_window
        .conf_scrollbars_unframed()
        .conf_centered_content(80);
    scroll_window
        .copy_combination(Some(KeyCombination::new(Key::Char('c'), &[KeyMod::Ctrl])))
        .select_all_combination(Some(KeyCombination::new(Key::Char('e'), &[KeyMod::Ctrl])));
    scroll_window.width(width).height(height);

    let wrap_at = cols.saturating_sub(4).min(80);
    scroll_window.add_embed(moose_clicker::build_moose_clicker());
    scroll_window.add_embed(logo::build_logo(wrap_at));

    scroll_window.on_window(|el, state, event| {
        if event.window == Window::Resize {
            let cols = Platform::columns();
            let (width, height) = layout::scroll_window_size(cols, Platform::rows());
            el.width(width).height(height);
            let big = cols >= 80;
            if big != state.logo_big {
                state.logo_big = big;
                let wrap_at = cols.saturating_sub(4).min(80);
                el.remove_embed("logo").add_embed(logo::build_logo(wrap_at));
            }
        }
        el.draw();
    });

    scroll_window
}
