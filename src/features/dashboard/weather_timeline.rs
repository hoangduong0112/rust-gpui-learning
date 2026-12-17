use gpui_kit::{
    ClickEvent, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, rgb,
};

use crate::{
    domain::{period::Period, timeline_info::TimelineInfo},
    features::dashboard::shared::{
        timeline_detail_panel::TimelineDetailPanel, timeline_header::TimelineHeader,
        timeline_picker::TimelinePicker,
    },
    shared::theme::SchemeExt,
};

pub struct WeatherTimelineCard {
    timeline: Vec<TimelineInfo>,
    selected: usize,
    sunrise: SharedString,
    sunset: SharedString,
}

impl WeatherTimelineCard {
    pub fn new(
        timeline: Vec<TimelineInfo>,
        sunrise: impl Into<SharedString>,
        sunset: impl Into<SharedString>,
    ) -> Self {
        let selected = timeline
            .iter()
            .position(|s| s.period == Period::Noon)
            .unwrap_or(0);
        Self {
            timeline,
            selected,
            sunrise: sunrise.into(),
            sunset: sunset.into(),
        }
    }
}

impl Render for WeatherTimelineCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let tabs = self
            .timeline
            .iter()
            .enumerate()
            .map(|(i, t)| TimelinePicker {
                index: i,
                timeline: t.clone(),
                selected: i == self.selected,
                on_select: Box::new(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if this.selected != i {
                        this.selected = i;
                        cx.notify();
                    }
                })),
            });

        let mut root = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_1()
            .flex_col()
            .border_1()
            .gap_4()
            .p_5()
            .rounded_3xl()
            .border_color(rgb(0x000000))
            .bg(s.card_bg)
            .child(TimelineHeader {
                sunrise: self.sunrise.clone(),
                sunset: self.sunset.clone(),
                slot_count: self.timeline.len(),
            })
            .child(div().flex().gap_3().children(tabs));

        if let Some(slot) = self.timeline.get(self.selected) {
            root = root.child(TimelineDetailPanel {
                timeline: slot.clone(),
            });
        }
        root
    }
}
