mod common;
use common::*;

use incredible::*;
use incredible_elements::ScrollArea;
use incredible_elements_text_fonts::{BlockCharsStr, BlockSize};
use incredible_website::ui::markdown_area;
use incredible_website::ui::state::State;

fn logo_size(area: &incredible_elements_extra::MarkdownArea<State>) -> Option<BlockSize> {
    let scroller = area
        .elements
        .cot::<ScrollArea<State>>()
        .into_iter()
        .next()?;
    let md = scroller
        .elements
        .cot::<incredible_elements_extra::Markdown<State>>()
        .into_iter()
        .next()?;
    for child in md.elements.cot::<BlockCharsStr<State>>() {
        if child.get_handle() == "logo" {
            return Some(child.get_size());
        }
    }
    None
}

#[test]
fn resize_across_80_cols_toggles_the_logo() {
    init_tests();
    let area = markdown_area::build_markdown_area();
    let mut state = State::default();

    area.trigger_on_window(&mut state, &resize(100, 24));
    assert_eq!(logo_size(&area), Some(BlockSize::Big));

    area.trigger_on_window(&mut state, &resize(50, 24));
    assert_eq!(logo_size(&area), Some(BlockSize::Small));
}
