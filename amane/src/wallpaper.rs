use crate::theme;
use amane::{Full, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Vertical, Zone};

pub fn view(_monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(Full)
        .space(Zone::Ignore)
        .layer(Layer::Background)
        .anchor_vertical(Vertical::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Image::cover(theme::WALLPAPER.as_str())),
        )
}
