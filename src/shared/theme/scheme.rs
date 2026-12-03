use gpui_kit::*;

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

#[derive(Clone, Copy, Debug)]
pub struct ColorScheme {
    pub is_dark: bool,

    pub apricot_accent: Hsla,
    pub lime_accent: Hsla,
    pub navy_surface: Hsla,
    pub on_navy_surface: Hsla,
    pub sky_wash: Hsla,
    pub success: Hsla,
    pub warning: Hsla,

    pub primary: Hsla,
    pub on_primary: Hsla,
    pub primary_container: Hsla,
    pub on_primary_container: Hsla,
    pub secondary: Hsla,
    pub on_secondary: Hsla,
    pub secondary_container: Hsla,
    pub on_secondary_container: Hsla,
    pub tertiary: Hsla,
    pub on_tertiary: Hsla,
    pub tertiary_container: Hsla,
    pub on_tertiary_container: Hsla,
    pub error: Hsla,
    pub on_error: Hsla,
    pub error_container: Hsla,
    pub on_error_container: Hsla,
    pub background: Hsla,
    pub on_background: Hsla,
    pub surface: Hsla,
    pub surface_dim: Hsla,
    pub surface_bright: Hsla,
    pub surface_container_lowest: Hsla,
    pub surface_container_low: Hsla,
    pub surface_container: Hsla,
    pub surface_container_high: Hsla,
    pub surface_container_highest: Hsla,
    pub on_surface: Hsla,
    pub surface_variant: Hsla,
    pub on_surface_variant: Hsla,
    pub outline: Hsla,
    pub outline_variant: Hsla,
    pub inverse_surface: Hsla,
    pub inverse_on_surface: Hsla,
    pub inverse_primary: Hsla,

    pub info: Hsla,
    pub on_info: Hsla,
    pub on_success: Hsla,
    pub on_warning: Hsla,
    pub on_lime: Hsla,
    pub sky_mid: Hsla,
    pub temp: [Hsla; 5],
}

impl ColorScheme {
    pub const LIGHT_NAME: &'static str = "Nhật Ký Thời Tiết Light";
    pub const DARK_NAME: &'static str = "Nhật Ký Thời Tiết Dark";

    pub fn light() -> Self {
        Self {
            is_dark: false,

            apricot_accent: hex(0xEF8B47),
            lime_accent: hex(0xCBE16E),
            navy_surface: hex(0x222940),
            on_navy_surface: hex(0xFFFFFF),
            sky_wash: hex(0xE5F3FB),
            success: hex(0x2E7D32),
            warning: hex(0xD97706),

            primary: hex(0xC25712),
            on_primary: hex(0xFFFFFF),
            primary_container: hex(0xFFE8D9),
            on_primary_container: hex(0x5C2200),
            secondary: hex(0x222940),
            on_secondary: hex(0xFFFFFF),
            secondary_container: hex(0xE8ECF4),
            on_secondary_container: hex(0x1E253B),
            tertiary: hex(0x4E6400),
            on_tertiary: hex(0xFFFFFF),
            tertiary_container: hex(0xE8F4B8),
            on_tertiary_container: hex(0x283500),
            error: hex(0xBA1A1A),
            on_error: hex(0xFFFFFF),
            error_container: hex(0xFFDAD6),
            on_error_container: hex(0x93000A),
            background: hex(0xFFFFFF),
            on_background: hex(0x1E253B),
            surface: hex(0xFFFFFF),
            surface_dim: hex(0xECEEF2),
            surface_bright: hex(0xFFFFFF),
            surface_container_lowest: hex(0xFFFFFF),
            surface_container_low: hex(0xF7F8FA),
            surface_container: hex(0xF1F3F6),
            surface_container_high: hex(0xE8EBEF),
            surface_container_highest: hex(0xDFE3E8),
            on_surface: hex(0x1E253B),
            surface_variant: hex(0xE8EBEF),
            on_surface_variant: hex(0x5A6275),
            outline: hex(0x8A92A6),
            outline_variant: hex(0xDCE0E8),
            inverse_surface: hex(0x222940),
            inverse_on_surface: hex(0xF7F8FA),
            inverse_primary: hex(0xFFB690),

            info: hex(0x2878B0),
            on_info: hex(0xFFFFFF),
            on_success: hex(0xFFFFFF),
            on_warning: hex(0x1E253B),
            on_lime: hex(0x283500),
            sky_mid: hex(0x6BB6E0),
            temp: [
                hex(0x6BB6E0),
                hex(0xCBE16E),
                hex(0xEF8B47),
                hex(0xC25712),
                hex(0xBA1A1A),
            ],
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,

            apricot_accent: hex(0xEF8B47),
            lime_accent: hex(0xCBE16E),
            navy_surface: hex(0x222940),
            on_navy_surface: hex(0xFFFFFF),
            sky_wash: hex(0x1C2B3D),
            success: hex(0x66BB6A),
            warning: hex(0xF59E0B),

            primary: hex(0xFFB690),
            on_primary: hex(0x552100),
            primary_container: hex(0x783100),
            on_primary_container: hex(0xFFDBCB),
            secondary: hex(0xBFC5E3),
            on_secondary: hex(0x1E253B),
            secondary_container: hex(0x323A54),
            on_secondary_container: hex(0xE8ECF4),
            tertiary: hex(0xCBE16E),
            on_tertiary: hex(0x283500),
            tertiary_container: hex(0x3B4D00),
            on_tertiary_container: hex(0xE8F4B8),
            error: hex(0xFFB4AB),
            on_error: hex(0x690005),
            error_container: hex(0x93000A),
            on_error_container: hex(0xFFDAD6),
            background: hex(0x141824),
            on_background: hex(0xF1F3F6),
            surface: hex(0x141824),
            surface_dim: hex(0x0E111A),
            surface_bright: hex(0x262D42),
            surface_container_lowest: hex(0x0E111A),
            surface_container_low: hex(0x1B2030),
            surface_container: hex(0x222940),
            surface_container_high: hex(0x2C344E),
            surface_container_highest: hex(0x363F5E),
            on_surface: hex(0xF1F3F6),
            surface_variant: hex(0x2C344E),
            on_surface_variant: hex(0xB4BCD0),
            outline: hex(0x7E869E),
            outline_variant: hex(0x323A54),
            inverse_surface: hex(0xF1F3F6),
            inverse_on_surface: hex(0x1E253B),
            inverse_primary: hex(0xC25712),

            // Bổ sung của app (ngoài design system)
            info: hex(0x6BB6E0),
            on_info: hex(0x0E2230),
            on_success: hex(0x0E2B10),
            on_warning: hex(0x2A1700),
            on_lime: hex(0x283500),
            sky_mid: hex(0x6BB6E0),
            temp: [
                hex(0x6BB6E0),
                hex(0xCBE16E),
                hex(0xEF8B47),
                hex(0xE0662A),
                hex(0xFF6B5E),
            ],
        }
    }

    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            Self::LIGHT_NAME => Some(Self::light()),
            Self::DARK_NAME => Some(Self::dark()),
            _ => None,
        }
    }
}
