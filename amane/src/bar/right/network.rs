use crate::theme;
use amane::{Color, Link, Network, Service, Text};

// -- Icon logic based off of state --
fn icon(link: Link, strength: u8) -> &'static str {
    match link {
        Link::Offline => "\u{f05aa}",
        Link::Wired => "\u{f0200}",
        Link::Wifi => match strength {
            0..=25 => "\u{f091f}",
            26..=50 => "\u{f0922}",
            51..=75 => "\u{f0925}",
            _ => "\u{f0928}",
        },
        Link::Other => "\u{f0582}",
    }
}

// -- Color logic --
fn color(link: Link) -> Color {
    match link {
        Link::Offline => Color::from(theme::MAUVE),
        Link::Wired => Color::from(theme::BLUE),
        Link::Wifi => Color::from(theme::TEXT),
        Link::Other => Color::from(theme::GREEN),
    }
}

pub fn view() -> Option<Text> {
    let network = Network::read();

    if network.connected() && !network.connecting() {
        return None;
    }

    let link = network.link();
    let strength = network.strength();

    // -- Widget formatting --
    let label = match link {
        Link::Offline => String::from("offline"),
        Link::Wired => String::from("wired"),
        Link::Wifi => format!("{strength}%"),
        Link::Other => String::from("connected"),
    };

    // -- Widget assembly --
    Some(Text::new(format!("{} {label}", icon(link, strength))).color(color(link)))
}
