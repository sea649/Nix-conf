mod left;
mod right;
use crate::theme;

use amane::{
    children, Center, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row, Size,
    Vertical, Widget, Zone,
};

pub fn view(monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(25.0)
        .space(Zone::Reserve)
        .layer(Layer::Top)
        .anchor_vertical(Vertical::Top)
        .child(Row::new(children![
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR)
                .padding(Padding {
                    left: 8.0,
                    ..Default::default()
                })
                .child(left::view(monitor)),
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR)
                .padding(Padding {
                    right: 8.0,
                    ..Default::default()
                })
                .child(right::view(monitor)),
        ]))
}

pub fn widget_box(content: impl Widget + 'static) -> Rectangle {
    const PADDING: Padding = Padding {
        top: 2.0,
        right: 10.0,
        bottom: 2.0,
        left: 10.0,
    };

    let width = match content.width() {
        Size::Fixed(width) => width + PADDING.left + PADDING.right,
        Size::Parent => 0.0,
    };

    Rectangle::new()
        .width(width)
        .height(20.0)
        .fill(theme::SURFACE_0_TRANSPARENT)
        .padding(PADDING)
        .align_child(Center, Center)
        .child(content)
}
