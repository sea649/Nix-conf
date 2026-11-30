use std::{collections::HashMap, fs, process::Command, time::Duration};

use amane::{Audio, Bluetooth, Brightness, Media, Service};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Volume,
    Brightness,
    Caps,
    Media,
}

pub struct Osd {
    volume: u8,
    muted: bool,
    brightness: u8,
    caps: bool,
    playing: bool,
    id: HashMap<Kind, u32>,
}

impl Service for Osd {
    fn new() -> Self {
        let audio = Audio::read();
        let volume = audio.volume();
        let muted = audio.muted();
        drop(audio);

        let brightness = Brightness::read().percent();

        let media = Media::read();
        let playing = media.playing();
        drop(media);

        Self {
            volume,
            muted,
            brightness,
            caps: caps_lock(),
            playing,
            id: HashMap::new(),
        }
    }

    fn interval() -> Duration {
        Duration::from_millis(250)
    }

    fn update(&mut self) -> bool {
        let audio = Audio::read();
        let volume = audio.volume();
        let muted = audio.muted();
        drop(audio);

        if (volume, muted) != (self.volume, self.muted) {
            self.volume = volume;
            self.muted = muted;

            if muted {
                self.show(Kind::Volume, "Volume", "  Muted");
            } else {
                let bluetooth = Bluetooth::read()
                    .devices()
                    .iter()
                    .any(|device| device.connected() && device.icon().starts_with("audio"));
                let icon = if bluetooth { " " } else { " " };

                self.show(Kind::Volume, "Volume", &format!("{icon}{volume}%"));
            }
        }

        let brightness = Brightness::read().percent();

        if brightness != self.brightness {
            self.brightness = brightness;
            self.show(Kind::Brightness, "Brightness", &format!("{brightness}%"));
        }

        let caps = caps_lock();

        if caps != self.caps {
            self.caps = caps;
            self.show(Kind::Caps, "Caps Lock", if caps { "On" } else { "Off" });
        }

        let media = Media::read();
        let playing = media.playing();
        let title = String::from(media.title());
        let artist = String::from(media.artist());
        drop(media);

        if playing && !self.playing {
            let body = match (title.is_empty(), artist.is_empty()) {
                (true, _) => String::from("Playing"),
                (false, true) => title,
                (false, false) => format!("{title} — {artist}"),
            };

            self.show(Kind::Media, "Now Playing", &body);
        }

        self.playing = playing;

        false
    }
}

impl Osd {
    fn show(&mut self, kind: Kind, summary: &str, body: &str) {
        let replace = self.id.get(&kind).copied().unwrap_or(0).to_string();

        let output = Command::new("notify-send")
            .args([
                "-u",
                "low",
                "-a",
                "osd",
                "-r",
                replace.as_str(),
                "-p",
                summary,
                body,
            ])
            .output();

        let Ok(output) = output else {
            return;
        };

        let id = String::from_utf8_lossy(&output.stdout);

        if let Ok(id) = id.trim().parse::<u32>() {
            self.id.insert(kind, id);
        }
    }
}

pub fn start() {
    drop(Osd::read());
}

fn caps_lock() -> bool {
    let Ok(entries) = fs::read_dir("/sys/class/leds") else {
        return false;
    };

    entries.flatten().any(|entry| {
        entry.file_name().to_string_lossy().ends_with("::capslock")
            && fs::read_to_string(entry.path().join("brightness"))
                .map(|value| value.trim() == "1")
                .unwrap_or(false)
    })
}
