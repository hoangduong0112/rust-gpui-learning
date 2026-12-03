pub struct WeatherCard {
    pub city: String,
    pub temp: f32,
    pub feels_like: f32,
    pub icon: String,
    pub weather: String,
    pub description: String,
    pub wind_speed: f32,
    pub humidity: f32,
    pub pressure: f32,
}

impl WeatherCard {
    pub fn new(data: WeatherCard) -> Self {
        Self {
            city: data.city,
            temp: data.temp,
            feels_like: data.feels_like,
            icon: data.icon,
            weather: data.weather,
            description: data.description,
            wind_speed: data.wind_speed,
            humidity: data.humidity,
            pressure: data.pressure,
        }
    }
}

impl Render for WeatherCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Weather in {}", self.city)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!(
                        "{} - {}°C (feels like {}°C)",
                        self.weather, self.temp, self.feels_like
                    )),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!(
                        "Wind: {} m/s | Humidity: {}% | Pressure: {} hPa",
                        self.wind_speed, self.humidity, self.pressure
                    )),
            )
    }
}
