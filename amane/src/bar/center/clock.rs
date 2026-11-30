use crate::theme;
use amane::{Color, Service, Text};
use std::time::Duration;

pub struct Clock {
    time: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            time: amane::output("date +\"%a, %d %h • %H•%M\""),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let time = amane::output("date +\"%a, %d %h • %H•%M\"");

        let changed = time != self.time;

        self.time = time;

        changed
    }
}

pub fn view() -> Option<Text> {
    let clock = Clock::read();

    Some(Text::new(clock.time.clone()).color(Color::from(theme::TEXT)))
}
