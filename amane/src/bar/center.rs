use amane::{Center, Monitor, Parent, Row, Widget};
mod clock;
pub fn view(_monitor: &Monitor) -> Row {
    let mut boxes: Vec<Box<dyn Widget>> = Vec::new();

    if let Some(text) = clock::view() {
        boxes.push(Box::new(super::widget_box(190.0, text)));
    }

    Row::new(boxes)
        .width(Parent)
        .height(Parent)
        .gap(6.0)
        .align(Center)
        .justify(Center)
}
