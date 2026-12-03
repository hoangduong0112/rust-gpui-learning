use crate::shared::theme::SchemeExt;
use gpui_kit::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div};

#[derive(IntoElement)]
pub struct MainTitle {
    pub title: String,
    pub current_date: String,
}

impl RenderOnce for MainTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();

        div()
            .px_5()
            .py_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(s.on_surface_variant)
                    .child(self.current_date),
            )
            .child(
                div()
                    .text_3xl()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(s.on_surface)
                    .child(self.title),
            )
    }
}
