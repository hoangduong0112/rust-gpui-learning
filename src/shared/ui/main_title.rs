use crate::shared::theme::SchemeExt;
use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};

#[derive(IntoElement)]
pub struct MainTitle {
    title: SharedString,
    current_date: SharedString,
    subtitle: Option<SharedString>,
}

impl MainTitle {
    pub fn new(title: impl Into<SharedString>, date: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            current_date: date.into(),
            subtitle: None,
        }
    }

    pub fn subtitle(mut self, v: impl Into<SharedString>) -> Self {
        self.subtitle = Some(v.into());
        self
    }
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
            .children(self.subtitle.map(|t| div().text_sm().child(t)))
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(s.on_surface)
                    .child(self.title),
            )
    }
}
