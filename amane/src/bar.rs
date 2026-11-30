mod center;
mod left;
mod right;
use crate::theme;

use amane::{
    children, Center, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row, Vertical,
    Widget, Zone,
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
                .child(center::view(monitor)),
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

pub fn widget_box(width: f32, content: impl Widget + 'static) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(20.0)
        .fill(theme::SURFACE_0_TRANSPARENT)
        .padding(Padding {
            top: 2.0,
            right: 10.0,
            bottom: 2.0,
            left: 10.0,
        })
        .align_child(Center, Center)
        .child(content)
}
