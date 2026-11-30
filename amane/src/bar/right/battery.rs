use crate::theme;
use amane::{Battery, Color, Service, Text};

// -- Battery icon logic --
pub fn icon(percent: u8, charging: bool) -> &'static str {
    if charging {
        return match percent {
            0..=10 => "\u{f089c}",
            11..=25 => "\u{f0086}",
            26..=35 => "\u{f0087}",
            36..=45 => "\u{f0088}",
            46..=55 => "\u{f089d}",
            56..=65 => "\u{f0089}",
            66..=75 => "\u{f089e}",
            76..=85 => "\u{f008a}",
            86..=95 => "\u{f008b}",
            _ => "\u{f0085}",
        };
    }

    match percent {
        0..=5 => "\u{f008e}",
        6..=15 => "\u{f007a}",
        16..=25 => "\u{f007b}",
        26..=35 => "\u{f007c}",
        36..=45 => "\u{f007d}",
        46..=55 => "\u{f007e}",
        56..=65 => "\u{f007f}",
        66..=75 => "\u{f0080}",
        76..=85 => "\u{f0081}",
        86..=95 => "\u{f0082}",
        _ => "\u{f0079}",
    }
}

// -- Icon color logic --
pub fn color(percent: u8, charging: bool) -> Color {
    if charging {
        Color::from(theme::GREEN)
    } else if percent <= 15 {
        Color::from(theme::RED)
    } else if percent <= 30 {
        Color::from(theme::YELLOW)
    } else {
        Color::from(theme::TEXT)
    }
}

pub fn view() -> Option<Text> {
    let battery = Battery::read();

    if !battery.present() {
        return None;
    }

    let percent = battery.percent();
    let charging = battery.charging();

    // -- Assembly of the widget --
    Some(
        Text::new(format!("{}% {}", percent, icon(percent, charging)))
            .color(color(percent, charging)),
    )
}
