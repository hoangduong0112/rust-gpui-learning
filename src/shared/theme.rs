mod kit;
mod scheme;

use gpui_kit::component::*;
use gpui_kit::*;

pub use scheme::ColorScheme;

struct ActiveScheme(ColorScheme);

impl Global for ActiveScheme {}

pub fn init(cx: &mut App) {
    let mode: ThemeMode = cx.window_appearance().into();
    let name = if mode.is_dark() {
        ColorScheme::DARK_NAME
    } else {
        ColorScheme::LIGHT_NAME
    };
    set_scheme(name, cx);
}

pub fn set_scheme(name: &str, cx: &mut App) -> bool {
    let Some(scheme) = ColorScheme::by_name(name) else {
        return false;
    };
    let mode = if scheme.is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    cx.set_global(ActiveScheme(scheme));

    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| theme.colors = scheme.kit_colors(theme.colors));
    true
}

pub trait SchemeExt {
    fn scheme(&self) -> ColorScheme;
}

impl SchemeExt for App {
    fn scheme(&self) -> ColorScheme {
        self.global::<ActiveScheme>().0
    }
}

impl ColorScheme {
    pub fn temp_color(&self, celsius: f32) -> Hsla {
        self.temp[temp_step(celsius)]
    }
}

fn temp_step(celsius: f32) -> usize {
    match celsius {
        c if c < 24.0 => 0,
        c if c < 30.0 => 1,
        c if c < 34.0 => 2,
        c if c < 38.0 => 3,
        _ => 4,
    }
}
