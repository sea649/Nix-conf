use crate::theme;
use amane::{
    children, output, Center, Color, End, Image, LayerWindow, Lock, Monitor, Padding, Parent,
    Rectangle, Service, Stack, Start, Text, TextInput,
};
use std::time::Duration;

struct Clock {
    time: String,
    date: String,
}

impl Service for Clock {
    fn new() -> Self {
        let (time, date) = read_clock();

        Self { time, date }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let (time, date) = read_clock();
        let changed = time != self.time || date != self.date;

        self.time = time;
        self.date = date;

        changed
    }
}

fn read_clock() -> (String, String) {
    let text = output("date +\"%H:%M|%A, %d %B %Y\"");

    match text.split_once('|') {
        Some((time, date)) => (String::from(time), String::from(date)),
        None => (text, String::new()),
    }
}

pub fn view(_: &Monitor) -> LayerWindow {
    let lock = Lock::read();
    let clock = Clock::read();

    let status = if lock.checking() {
        "checking..."
    } else if lock.failed() {
        "wrong password"
    } else {
        "locked"
    };

    // the compositor sizes lock screens to the monitor, so this size is never used
    LayerWindow::new()
        .width(1.0)
        .height(1.0)
        .child(Stack::new(children![
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Image::cover(theme::LOCK_WALLPAPER)),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Image::contain(theme::LOCK_WALLPAPER_OVERLAY)),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .translate(0.0, -80.0)
                .child(
                    Rectangle::new()
                        .width(125.0)
                        .height(125.0)
                        .fill(Image::contain(theme::PROFILE))
                        .border(6.0, theme::MAUVE),
                ),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(
                    Rectangle::new()
                        .width(300.0)
                        .height(40.0)
                        .fill(theme::BASE)
                        .border(4.0, theme::MAUVE)
                        .translate(0.0, 55.0)
                        .padding(8.0)
                        .child(
                            TextInput::new("password")
                                .placeholder("password")
                                .password()
                                .focused()
                                .color(Color::from(theme::TEXT))
                                .on_submit(|password| Lock::unlock(&password)),
                        ),
                ),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(Text::new(status).size(24.0).color(Color::WHITE)),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(Padding {
                    right: 30.0,
                    ..Default::default()
                })
                .align_child(End, Start)
                .child(
                    Text::new(clock.time.clone())
                        .size(90.0)
                        .color(Color::from(theme::TEXT)),
                ),
            // date, 150 down from the top
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(Padding {
                    top: 150.0,
                    right: 30.0,
                    ..Default::default()
                })
                .align_child(End, Start)
                .child(
                    Text::new(clock.date.clone())
                        .size(25.0)
                        .color(Color::from(theme::TEXT)),
                ),
        ]))
}
