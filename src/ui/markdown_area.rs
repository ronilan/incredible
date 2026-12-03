use crate::ui::{logo, moose_clicker};
use incredible::*;
use incredible_elements::ScrollArea;
use incredible_elements_extra::{Markdown, MarkdownArea};
use incredible_elements_text_fonts::{BlockCharsStr, BlockSize};

use crate::ui::state::State;

pub fn build_markdown_area() -> MarkdownArea<State> {
    let markdown_area = MarkdownArea::default();
    markdown_area
        .conf_scrollbars_unframed()
        .clip_padding(ClipPadding::new(0,2,0,1))
        .conf_centered_content(80)
        .copy_combination(Some(KeyCombination::new(Key::Char('c'), &[KeyMod::Ctrl])))
        .select_all_combination(Some(KeyCombination::new(Key::Char('e'), &[KeyMod::Ctrl])));

    let wrap_at = Platform::columns()
        .saturating_sub(4)
        .min(80);
    markdown_area.add_embed(moose_clicker::build_moose_clicker());
    markdown_area.add_embed(logo::build_logo(wrap_at));

    markdown_area.on_window(|el, _state, event| {
        if event.window == Window::Resize {
            // Keep right side gap that match the scroll bar for readability on mobile.
            let width = event.columns.saturating_sub(1);
            el.width(width).height(event.rows);
            let wrap_at = width.min(80);

            // Responsive logo
            let desired_big = wrap_at >= 80;
            let mut current: Option<BlockSize> = None;
            if let Some(scroller) = el.elements.cot::<ScrollArea<State>>().into_iter().next() {
                if let Some(md) = scroller
                    .elements
                    .cot::<Markdown<State>>()
                    .into_iter()
                    .next()
                {
                    for child in md.elements.cot::<BlockCharsStr<State>>() {
                        if child.get_handle() == "logo" {
                            current = Some(child.get_size());
                            break;
                        }
                    }
                }
            }

            let needs_update = match current {
                Some(size) => (size == BlockSize::Big) != desired_big,
                None => true,
            };
            if needs_update {
                el.remove_embed("logo");
                el.add_embed(logo::build_logo(wrap_at));
            }
        }
        el.draw();
    });

    markdown_area
}
