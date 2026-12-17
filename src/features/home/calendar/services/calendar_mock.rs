//! DỮ LIỆU GIẢ cho dải dự báo trong thiết kế. Giá trị suy ra từ ngày (cố định, không ngẫu nhiên).
//! Khi nối API thật: thay hàm này bằng một `Query` như ví dụ thời tiết trước, UI không đổi.

use jiff::civil::Date;

#[derive(Clone, Debug)]
pub struct DayWeather {
    pub high: i32,
    pub low: i32,
    pub description: &'static str,
    pub rain_chance: u8,
}

pub fn sample_weather(date: Date) -> DayWeather {
    const DESC: [&str; 4] = [
        "Sáng nắng nhẹ, chiều gió mát",
        "Nhiều mây, có thể mưa rào",
        "Nắng đẹp cả ngày",
        "Trời âm u, chiều tối có mưa",
    ];
    let n = date.day_of_year() as u32;
    DayWeather {
        high: 27 + (n % 5) as i32,
        low: 22 + (n % 3) as i32,
        description: DESC[(n % 4) as usize],
        rain_chance: ((n * 37) % 70) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn deterministic_and_sane() {
        let d = date(2026, 12, 2);
        let a = sample_weather(d);
        let b = sample_weather(d);
        assert_eq!(
            (a.high, a.low, a.rain_chance),
            (b.high, b.low, b.rain_chance)
        );
        assert!(a.high > a.low);
        assert!(a.rain_chance < 100);
    }
}
