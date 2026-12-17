use gpui_kit::{Rgba, SharedString, rgb};

use crate::domain::period::Period;

#[derive(Clone, Debug)]
pub struct TimelineInfo {
    pub period: Period,
    pub temp: i32,
    pub summary: SharedString,
    pub icon: &'static str,
    pub wind: SharedString,
    pub uv: f32,
}

pub struct UvLevel {
    advice: &'static str,
    bg: Rgba,
    fg: Rgba,
}

pub fn uv_level(uv: f32) -> UvLevel {
    match uv {
        0.0..=2.0 => UvLevel {
            advice: "an toàn khi ra ngoài",
            bg: rgb(0xE3F4E8),
            fg: rgb(0x1F6B3A),
        },
        3.0..=5.0 => UvLevel {
            advice: "nên dùng kem chống nắng",
            bg: rgb(0xFFF3D6),
            fg: rgb(0x7A5A00),
        },
        6.0..=7.0 => UvLevel {
            advice: "nên mang kính râm",
            bg: rgb(0xFCE9DC),
            fg: rgb(0x7A3A12),
        },
        8.0..=10.0 => UvLevel {
            advice: "hạn chế ra nắng, che chắn kỹ",
            bg: rgb(0xFADADA),
            fg: rgb(0x8A1F1F),
        },
        _ => UvLevel {
            advice: "tránh ra ngoài giữa trưa",
            bg: rgb(0xEBDDF7),
            fg: rgb(0x4B1F7A),
        },
    }
}

impl UvLevel {
    pub fn advice(&self) -> &'static str {
        self.advice
    }

    pub fn bg(&self) -> Rgba {
        self.bg
    }

    pub fn fg(&self) -> Rgba {
        self.fg
    }
}

impl TimelineInfo {
    pub fn cloudy_day() -> Vec<TimelineInfo> {
        vec![
            TimelineInfo {
                period: Period::Morning,
                temp: 22,
                summary: "Nhiều mây".into(),
                icon: "icons/cloud.svg",
                wind: "Gió Tây 5 km/h".into(),
                uv: 2.0,
            },
            TimelineInfo {
                period: Period::Noon,
                temp: 29,
                summary: "Ít mây".into(),
                icon: "icons/cloud-sun.svg",
                wind: "Gió Tây Nam 9 km/h".into(),
                uv: 5.0,
            },
            TimelineInfo {
                period: Period::Afternoon,
                temp: 28,
                summary: "Mưa 15%".into(),
                icon: "icons/cloud-sun.svg",
                wind: "Gió Nam 8 km/h".into(),
                uv: 4.0,
            },
            TimelineInfo {
                period: Period::Evening,
                temp: 24,
                summary: "Se lạnh nhẹ".into(),
                icon: "icons/moon.svg",
                wind: "Gió Đông 6 km/h".into(),
                uv: 0.0,
            },
        ]
    }
}
