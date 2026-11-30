use crate::{osd, theme};
use amane::{
    children, Color, Column, Horizontal, Layer, LayerWindow, Monitor, Notification, Notifications,
    Parent, Rectangle, Service, Text, Urgency, Vertical, Widget,
};
use std::time::{Duration, SystemTime};

fn lifetime(urgency: Urgency) -> Duration {
    match urgency {
        Urgency::Low => Duration::from_secs(3),
        Urgency::Normal => Duration::from_secs(5),
        Urgency::Critical => Duration::from_secs(7),
    }
}

struct Expiry;

impl Service for Expiry {
    fn new() -> Self {
        Self
    }

    fn interval() -> Duration {
        Duration::from_millis(500)
    }

    fn update(&mut self) -> bool {
        let now = SystemTime::now();

        let ids = {
            let notifications = Notifications::read();

            notifications
                .list()
                .iter()
                .filter(|notification| {
                    now.duration_since(notification.received())
                        .unwrap_or_default()
                        >= lifetime(notification.urgency())
                })
                .map(|notification| notification.id())
                .collect::<Vec<_>>()
        };

        for id in ids {
            Notifications::dismiss(id);
        }

        false
    }
}

#[derive(Clone)]
struct Entry {
    summary: String,
    app: String,
    urgency: &'static str,
    body: String,
}

const HISTORY_LIMIT: usize = 100;

pub struct History {
    entries: Vec<Entry>,
    last_id: u32,
}

impl Service for History {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            last_id: 0,
        }
    }

    fn interval() -> Duration {
        Duration::from_millis(500)
    }

    fn update(&mut self) -> bool {
        let notifications = Notifications::read();
        let mut changed = false;

        for notification in notifications.list() {
            if notification.id() <= self.last_id {
                continue;
            }

            self.last_id = notification.id();

            self.entries.push(Entry {
                summary: notification.summary().to_string(),
                body: notification.body().to_string(),
                app: notification.app_name().to_string(),
                urgency: match notification.urgency() {
                    Urgency::Low => "low",
                    Urgency::Normal => "normal",
                    Urgency::Critical => "critical",
                },
            });

            changed = true;
        }

        if self.entries.len() > HISTORY_LIMIT {
            let extra = self.entries.len() - HISTORY_LIMIT;
            self.entries.drain(..extra);
        }

        changed
    }
}

pub fn history_json() -> String {
    let history = History::read();
    let mut out = String::from("[");

    for (index, entry) in history.entries.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }

        out.push_str("{\"summary\":\"");
        escape_json(&mut out, &entry.summary);
        out.push_str("\",\"app_name\":\"");
        escape_json(&mut out, &entry.app);
        out.push_str("\",\"urgency\":\"");
        out.push_str(entry.urgency);
        out.push_str("\",\"body\":\"");
        escape_json(&mut out, &entry.body);
        out.push_str("\"}");
    }

    out.push(']');

    out
}

fn escape_json(out: &mut String, text: &str) {
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            letter if (letter as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", letter as u32));
            }
            letter => out.push(letter),
        }
    }
}

const CARD_WIDTH: f32 = 400.0;
const CARD_PADDING: f32 = 12.0;
const BODY_LINES: usize = 3;

pub fn view(_monitor: &Monitor) -> LayerWindow {
    drop(Expiry::read());
    drop(History::read());
    osd::start();
    let notifications = Notifications::read();

    let mut cards: Vec<Box<dyn Widget>> = Vec::new();

    for notification in notifications.list() {
        cards.push(Box::new(card(notification)));
    }

    LayerWindow::new()
        .width(400.0)
        .height(600.0)
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Right)
        .layer(Layer::Overlay)
        .visible(!notifications.list().is_empty())
        .child(Column::new(cards).gap(8.0))
}

pub fn card(notification: &Notification) -> Rectangle {
    let border = match notification.urgency() {
        Urgency::Critical => theme::RED,
        Urgency::Low => theme::LAVENDER,
        Urgency::Normal => theme::MAUVE,
    };

    let id = notification.id();

    let title = Text::new(notification.summary())
        .size(16.0)
        .elide()
        .color(Color::from(theme::TEXT));

    let body = Text::new(notification.body())
        .size(14.0)
        .wrap()
        .max_lines(BODY_LINES)
        .elide()
        .color(Color::from(theme::SUBTEXT_1));

    let gap = 4.0;
    let inner_width = CARD_WIDTH - CARD_PADDING * 2.0;

    let height =
        CARD_PADDING * 2.0 + title.height_in(inner_width) + gap + body.height_in(inner_width);

    Rectangle::new()
        .width(Parent)
        .height(height)
        .fill(theme::NOTIFICATION_BACKGROUND)
        .border(2.0, border)
        .padding(CARD_PADDING)
        .on_click(move |_| Notifications::click(id))
        .child(Column::new(children![title, body]).gap(gap))
}
