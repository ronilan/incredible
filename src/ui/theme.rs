use incredible::*;
use incredible_elements::{
    HorizontalLineKind, HorizontalLineStyle, VerticalLineKind, VerticalLineStyle,
};
use incredible_helpers_effects::*;

pub fn build_theme() {
    theme_rule::<Style>("Markdown", |s| {
        s.hovered.pointer.set(Some(PointerShape::Text));
    });

    theme_rule::<Style>("Markdown::Heading1", |s| {
        s.base.decor.color.set(Some(Color::from(12)));
    });
    theme_rule::<Style>("Markdown::Heading2", |s| {
        s.base.decor.color.set(Some(Color::from(13)));
    });
    theme_rule::<Style>("Markdown::Heading3", |s| {
        s.base.decor.color.set(Some(Color::from(14)));
    });

    theme_rule::<Style>("MarkdownParagraph::Link", |s| {
        s.base.decor.underline.set(Some(UnderlineKind::Dotted));
        s.hovered.decor.color.set(Some(Color::from(11)));
    });

    theme_rule::<Style>("MarkdownParagraph::FootnoteLink", |s| {
        s.base.decor.faint.set(Some(true));
        s.hovered.decor.faint.set(Some(false));
        s.hovered.decor.color.set(Some(Color::from(12)));
    });

    theme_rule::<Style>("MarkdownParagraph::FootnoteBackLink", |s| {
        s.base.decor.faint.set(Some(true));
        s.hovered.decor.faint.set(Some(false));
        s.hovered.decor.color.set(Some(Color::from(12)));
    });

    theme_rule::<Style>("ScrollArea::VerticalScrollbar", |s| {
        s.base.decor.faint.set(Some(true));
        s.dragged.decor.faint.set(Some(false));
    });

    theme_rule::<VerticalLineStyle>("ScrollArea::VerticalScrollbar", |s| {
        s.base.kind.set(Some(VerticalLineKind::Thin));
        s.hovered.kind.set(Some(VerticalLineKind::Thick));
        s.dragged.kind.set(Some(VerticalLineKind::Thick));
    });

    theme_rule::<Style>("ScrollArea::Horizontalcrollbar", |s| {
        s.base.decor.faint.set(Some(true));
        s.dragged.decor.faint.set(Some(false));
    });

    theme_rule::<HorizontalLineStyle>("ScrollArea::HorizontalScrollbar", |s| {
        s.base.kind.set(Some(HorizontalLineKind::Thin));
        s.hovered.kind.set(Some(HorizontalLineKind::Thick));
        s.dragged.kind.set(Some(HorizontalLineKind::Thick));
    });

    theme_rule::<Style>("MarkdownRule::HorizontalLine", |s| {
        s.base.decor.faint.set(Some(true));
    });

    theme_rule::<HorizontalLineStyle>("MarkdownRule::HorizontalLine", |s| {
        s.base.kind.set(Some(HorizontalLineKind::Dotted));
    });

    theme_rule::<Style>("UrlBar", |s| {
        s.base.decor.faint.set(Some(true));
        s.base.decor.color.set(Some(Color::from(7)));
    });

    transform_rule("GradientLabel", |flattened, progress| {
        gradient_color(
            &[
                Color::ansi(4),
                Color::ansi(5),
                Color::ansi(6),
                Color::ansi(4),
            ],
            GradientDirection::Horizontal,
            flattened,
            progress,
        )
    });
}
