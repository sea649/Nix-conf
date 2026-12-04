use std::{thread, time::Duration};
use crate::theme;
use amane::{Argument, Bus, Button, Color, Scroll, Service, Text};

#[derive(Default, Clone, PartialEq)]
pub struct Profiles {
    active: String,
    available: Vec<String>,
}

impl Service for Profiles {
    fn new() -> Self {
        read()
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn listen() {
        loop {
            thread::sleep(Self::interval());

            let fresh = read();

            if fresh == *Self::read() {
                continue;
            }

            *Self::write() = fresh;
        }
    }
}

const NAMES: [(&str, &str); 2] = [
    (
        "org.freedesktop.UPower.PowerProfiles",
        "/org/freedesktop/UPower/PowerProfiles",
    ),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
];

const ORDER: [&str; 3] = ["power-saver", "balanced", "performance"];

fn read() -> Profiles {
    for (name, path) in NAMES {
        let bus = Bus::system();

        let active = bus.property(name, path, name, "ActiveProfile");

        if active.text().is_empty() {
            continue;
        }

        let offered = bus.property(name, path, name, "Profiles");

        let available = ORDER
            .iter()
            .filter(|wanted| {
                offered
                    .list()
                    .iter()
                    .any(|profile| profile.get("Profile").text() == **wanted)
            })
            .map(|name| name.to_string())
            .collect();

        return Profiles {
            active: active.text().to_string(),
            available,
        };
    }

    Profiles::default()
}

fn publish(fresh: Profiles) {
    if fresh != *Profiles::read() {
        *Profiles::write() = fresh;
    }
}

fn pick(profile: &str) {
    if !Profiles::read()
        .available
        .iter()
        .any(|name| name == profile)
    {
        return;
    }

    Profiles::write().active = profile.to_string();

    let profile = profile.to_string();

    thread::spawn(move || {
        for (name, path) in NAMES {
            let bus = Bus::system();

            if bus
                .property(name, path, name, "ActiveProfile")
                .text()
                .is_empty()
            {
                continue;
            }

            bus.set_property(
                name,
                path,
                name,
                "ActiveProfile",
                Argument::from(profile.as_str()),
            );

            break;
        }

        publish(read());
    });
}

fn step(by: i32) {
    let (active, available) = {
        let profiles = Profiles::read();

        (profiles.active.clone(), profiles.available.clone())
    };

    let Some(at) = available.iter().position(|name| *name == active) else {
        return;
    };

    let next = (at as i32 + by).rem_euclid(available.len() as i32);

    pick(&available[next as usize]);
}

fn icon(profile: &str) -> &'static str {
    match profile {
        "power-saver" => "\u{f032a}",
        "balanced" => "\u{f05d1}",
        "performance" => "\u{f04d5}",
        _ => "\u{f0241}",
    }
}

fn color(profile: &str) -> Color {
    match profile {
        "power-saver" => Color::from(theme::GREEN),
        "balanced" => Color::from(theme::BLUE),
        "performance" => Color::from(theme::PEACH),
        _ => Color::from(theme::TEXT),
    }
}

pub fn cycle(_: Button) {
    step(1);
}

pub fn scroll(scroll: Scroll) {
    step(if scroll.y < 0.0 { 1 } else { -1 });
}

pub fn view() -> Option<Text> {
    let profiles = Profiles::read();

    if profiles.available.is_empty() {
        return None;
    }

    let active = profiles.active.as_str();

    Some(Text::new(icon(active)).color(color(active)))
}
