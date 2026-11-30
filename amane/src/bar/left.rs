use crate::theme;
use amane::{
    Button, Center, Color, Media, Monitor, Parent, Row, Scroll, Service, Start, Text, Widget,
};

fn pause_toggle(_: Button) {
    Media::play_pause();
}

fn prev_next(scroll: Scroll) {
    if scroll.y < 0.0 {
        Media::previous();
    } else {
        Media::next();
    };
}

pub fn view(_monitor: &Monitor) -> Row {
    let mut boxes: Vec<Box<dyn Widget>> = Vec::new();

    let media = Media::read();

    let (symbol, color) = if media.playing() {
        ("󰏤", Color::from(theme::TEXT))
    } else {
        ("󰐊", Color::from(theme::MAUVE))
    };

    let label = format!("{} {}", symbol, media.title(),);

    boxes.push(Box::new(
        super::widget_box(240.0, Text::new(label).elide().color(Color::from(color)))
            .on_click(pause_toggle)
            .on_scroll(prev_next),
    ));

    Row::new(boxes)
        .width(Parent)
        .height(Parent)
        .gap(6.0)
        .align(Center)
        .justify(Start)
}
