use std::{fs, time::Duration};

use amane::{Audio, Bluetooth, Brightness, Media, Service};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Volume,
    Brightness,
    Caps,
    Media,
}

impl Kind {
    fn tag(self) -> &'static str {
        match self {
            Self::Volume => "osd-volume",
            Self::Brightness => "osd-brightness",
            Self::Caps => "osd-caps",
            Self::Media => "osd-media",
        }
    }
}

pub struct Osd {
    volume: u8,
    muted: bool,
    brightness: u8,
    caps: bool,
    playing: bool,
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
                self.show(Kind::Volume, "Volume", "  Muted", Some(0));
            } else {
                let bluetooth = Bluetooth::read()
                    .devices()
                    .iter()
                    .any(|device| device.connected() && device.icon().starts_with("audio"));
                let icon = if bluetooth { " " } else { " " };

                self.show(
                    Kind::Volume,
                    "Volume",
                    &format!("{icon}{volume}%"),
                    Some(volume),
                );
            }
        }

        let brightness = Brightness::read().percent();

        if brightness != self.brightness {
            self.brightness = brightness;
            self.show(
                Kind::Brightness,
                "Brightness",
                &format!("{brightness}%"),
                Some(brightness),
            );
        }

        let caps = caps_lock();

        if caps != self.caps {
            self.caps = caps;
            self.show(
                Kind::Caps,
                "Caps Lock",
                if caps { "On" } else { "Off" },
                None,
            );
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

            self.show(Kind::Media, "Now Playing", &body, None);
        }

        self.playing = playing;

        false
    }
}

impl Osd {
    fn show(&self, kind: Kind, summary: &str, body: &str, value: Option<u8>) {
        let value = value
            .map(|value| format!(" -h int:value:{value}"))
            .unwrap_or_default();

        amane::spawn(&format!(
            "notify-send -u low -a osd -t 2000 -h string:x-dunst-stack-tag:{}{value} {} {}",
            kind.tag(),
            quote(summary),
            quote(body),
        ));
    }
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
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
