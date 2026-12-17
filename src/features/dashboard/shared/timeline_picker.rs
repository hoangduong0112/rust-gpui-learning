use gpui_kit::{
    App, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px, svg,
};

use crate::{domain::timeline_info::TimelineInfo, shared::theme::SchemeExt};

#[derive(IntoElement)]
pub struct TimelinePicker {
    pub index: usize,
    pub timeline: TimelineInfo,
    pub selected: bool,
    pub on_select: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
}

impl RenderOnce for TimelinePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();
        let (bg, fg, sub, icon) = if self.selected {
            (
                s.selected_bg,
                s.selected_text,
                s.selected_sub,
                s.selected_icon,
            )
        } else {
            (s.surface, s.text, s.text_muted, s.accent)
        };
        let hover_bg = if self.selected {
            s.primary
        } else {
            s.surface_hover
        };

        div()
            .id(("period-tab", self.index))
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .py_3()
            .rounded_2xl()
            .bg(bg)
            .cursor_pointer()
            .hover(move |s| s.border_color(hover_bg))
            .on_click(self.on_select)
            .child(
                div()
                    .text_sm()
                    .text_color(sub)
                    .child(self.timeline.period.label()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(self.timeline.icon)
                            .size(px(26.))
                            .text_color(icon),
                    )
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(format!("{}°", self.timeline.temp)),
                    ),
            )
            .child(div().text_sm().text_color(sub).child(self.timeline.summary))
    }
}
