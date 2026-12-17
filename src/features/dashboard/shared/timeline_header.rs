use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
    svg,
};

use crate::shared::theme::SchemeExt;

#[derive(IntoElement)]
pub struct TimelineHeader {
    pub sunrise: SharedString,
    pub sunset: SharedString,
    pub slot_count: usize,
}

impl RenderOnce for TimelineHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let s = _cx.scheme();
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(34.))
                    .px_3()
                    .rounded_full()
                    .border_1()
                    .border_color(s.card_border)
                    .bg(s.surface)
                    .child(
                        svg()
                            .path("icons/sun.svg")
                            .size(px(18.))
                            .text_color(s.accent),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.text)
                            .child(format!("{} – {}", self.sunrise, self.sunset)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child(format!("{} khung giờ trong ngày", self.slot_count)),
            )
    }
}
