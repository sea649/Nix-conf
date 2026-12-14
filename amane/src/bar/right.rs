use crate::theme;
use amane::{
    Audio, Bluetooth, Brightness, Button, Center, Color, Cpu, End, Memory, Monitor, Parent, Row,
    Scroll, Service, Text, Widget,
};

mod battery;
mod network;

fn stat(percent: u8, label: &str) -> Text {
    Text::new(format!("{percent}% {label}")).color(Color::from(theme::TEXT))
}

// -- Audio functions --
fn mute(_: Button) {
    Audio::toggle_mute();
}

fn volscroll(scroll: Scroll) {
    let audio = Audio::read();
    let volume = i32::from(audio.volume());
    drop(audio);

    let step = if scroll.y < 0.0 { 5 } else { -5 };
    let changed = (volume + step).clamp(0, 100);

    Audio::set_volume(changed as u8);
}

// -- Network functions --
fn open_network(_: Button) {
    amane::spawn("footclient --title=otter-launcher -e otter-launcher wi");
}

// -- System monitor --
fn open_monitor(_: Button) {
    amane::spawn("umbriel msg scratchpad-toggle bottom");
}

fn brightness_scroll(scroll: Scroll) {
    let brightness = i32::from(Brightness::read().percent());

    let step = if scroll.y < 0.0 { 5 } else { -5 };

    let changed = (brightness + step).clamp(0, 100);

    Brightness::set(changed as u8);
}
// -- Main view --
pub fn view(_monitor: &Monitor) -> Row {
    let mut boxes: Vec<Box<dyn Widget>> = Vec::new();

    // -- Audio widget --
    let audio = Audio::read();

    // -- Audio icon logic --
    let bluetooth_audio = Bluetooth::read()
        .devices()
        .iter()
        .any(|device| device.connected() && device.icon().starts_with("audio"));

    let audio_icon = if bluetooth_audio { " " } else { " " };

    // -- Muted logic --
    let (muted, audio_color) = if audio.muted() {
        (String::from(" "), Color::from(theme::MAUVE))
    } else {
        (
            format!("{}{}%", audio_icon, audio.volume()),
            Color::from(theme::TEXT),
        )
    };

    // -- Pushes the widget --
    boxes.push(Box::new(
        super::widget_box(Text::new(muted).color(Color::from(audio_color)))
            .on_click(mute)
            .on_scroll(volscroll),
    ));

    // -- Network widget --
    if let Some(network) = network::view() {
        boxes.push(Box::new(
            super::widget_box(network).on_click(open_network),
        ));
    }

    // -- Cpu widget --
    let cpu = Cpu::read().percent();
    boxes.push(Box::new(
        super::widget_box(stat(cpu, "")).on_click(open_monitor),
    ));

    // -- Memory widget --
    let memory = Memory::read().percent();
    boxes.push(Box::new(
        super::widget_box(stat(memory, "")).on_click(open_monitor),
    ));

    // -- Brightness widget --
    let brightness = {
        let brightness = Brightness::read();
        brightness.present().then(|| brightness.percent())
    };
    if let Some(brightness) = brightness {
        boxes.push(Box::new(
            super::widget_box(stat(brightness, "")).on_scroll(brightness_scroll),
        ));
    }

    // -- Battery widget --
    if let Some(text) = battery::view() {
        boxes.push(Box::new(super::widget_box(text)));
    }

    Row::new(boxes)
        .width(Parent)
        .height(Parent)
        .gap(6.0)
        .align(Center)
        .justify(End)
}
