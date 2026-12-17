use gpui_kit::{
    Context, FontWeight, IntoElement, ObjectFit, ParentElement, Render, Styled, StyledImage,
    Window, div, img, px, rgb,
};

use crate::domain::weather::Weather;
use crate::features::dashboard::weather_stat_chip::WeatherStatChip;
use crate::shared::theme::SchemeExt;

pub struct WeatherCard {
    weather: Weather,
}

impl WeatherCard {
    pub fn new(weather: Weather) -> Self {
        Self { weather }
    }
}

impl Render for WeatherCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let city = &self.weather.city;

        div()
            .relative()
            .w_full()
            .h_full()
            .p_4()
            .rounded_3xl()
            .border(px(1.))
            .shadow_2xl()
            .child(
                img("image/sunny_bg.png")
                    .absolute()
                    .overflow_hidden()
                    .inset_0()
                    .rounded_3xl()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .items_center()
                    .justify_between()
                    .gap_10()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .h_full()
                            .gap_2()
                            .child(div().bg(rgb(0xFFFFFF)).rounded_full().w(px(40.)).h(px(40.)))
                            .child(
                                div()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_2xl()
                                            .font_weight(FontWeight::BOLD)
                                            .child("Thời tiết hiện tại"),
                                    )
                                    .child(div().text_sm().child("Nắng nhẹ, có mây rải rác")),
                            ),
                    )
                    .child(
                        div()
                            .bg(rgb(0xFFFFFF))
                            .rounded_2xl()
                            .px_2()
                            .py_1()
                            .shadow_sm()
                            .border(px(1.))
                            .child("14:30"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .items_start()
                            .text_size(px(56.))
                            .font_weight(FontWeight::BOLD)
                            .child("32°"),
                    )
                    .child(
                        div()
                            .flex_col()
                            .items_start()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_start()
                                    .gap_3()
                                    .child(
                                        div()
                                            .bg(rgb(0xFFFFFF))
                                            .rounded_2xl()
                                            .px_2()
                                            .py_1()
                                            .shadow_sm()
                                            .border(px(1.))
                                            .text_sm()
                                            .child("Cảm giác như 30C"),
                                    )
                                    .child(
                                        div()
                                            .bg(rgb(0xFFD700))
                                            .rounded_2xl()
                                            .px_2()
                                            .py_1()
                                            .shadow_sm()
                                            .border(px(1.))
                                            .text_sm()
                                            .child("AQI 42"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child("Cao 31°")
                                    .child("•")
                                    .child("Thấp 23°"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .mt_auto()
                    .gap_2()
                    .child(
                        WeatherStatChip::new("Áp suất".into(), "1012".into(), Some("hPa".into()))
                            .bg(rgb(0x222940))
                            .text_color(rgb(0xFFFFFF))
                            .flex_1(),
                    )
                    .child(
                        WeatherStatChip::new("Tầm nhìn".into(), "9.2".into(), Some("km".into()))
                            .bg(rgb(0xCBE16E))
                            .flex_1(),
                    )
                    .child(
                        WeatherStatChip::new("Độ ẩm".into(), "68".into(), Some("%".into()))
                            .bg(rgb(0xFFFFFF2))
                            .flex_1(),
                    ),
            )
    }
}
