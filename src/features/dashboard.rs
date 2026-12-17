use gpui_kit::*;

use crate::{
    domain::{timeline_info::TimelineInfo, weather::Weather},
    features::{
        dashboard::weather_timeline::WeatherTimelineCard,
        home::calendar::{
            model::calendar::CalendarModel,
            utils::date_utils::JsonFileStore,
            view::calendar::CalendarSidebar,
        },
    },
};
use std::sync::Arc;

mod shared;
mod weather_card;
mod weather_stat_chip;
mod weather_timeline;

use weather_card::WeatherCard;

pub struct DashboardView {
    weather_card: Entity<WeatherCard>,
    weather_timeline: Entity<WeatherTimelineCard>,
    calendar: Entity<CalendarSidebar>,
}

impl DashboardView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weather = cx.new(|_| {
            WeatherCard::new(Weather {
                city: "Ho Chi Minh".into(),
            })
        });
        let timeline = cx.new(|_| {
            WeatherTimelineCard::new(TimelineInfo::cloudy_day(), "06:15", "17:50")
        });

        let store_path = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("rust-gpui-learning")
            .join("calendar.json");
        let model = cx.new(|_| CalendarModel::new(Arc::new(JsonFileStore::new(store_path))));
        let calendar = cx.new(|cx| CalendarSidebar::new(model, window, cx));

        Self {
            weather_card: weather,
            weather_timeline: timeline,
            calendar,
        }
    }
}

impl Render for DashboardView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_row()
            .p_6()
            .gap_4()
            .overflow_hidden()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .w_full()
                            .h(px(260.))
                            .flex()
                            .flex_row()
                            .min_w_0()
                            .gap_4()
                            .child(div().flex_1().h_full().child(self.weather_card.clone()))
                            .child(div().flex_1().h_full().child(self.weather_timeline.clone())),
                    ),
            )
            .child(
                div()
                    .w(px(380.))
                    .h_full()
                    .flex_none()
                    .overflow_hidden()
                    .child(self.calendar.clone()),
            )
    }
}
