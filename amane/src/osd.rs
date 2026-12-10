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
                self.show(Kind::Volume, "Volume", "  Muted", Some(0), None);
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
                    None,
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
                None,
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
                None,
            );
        }

        let media = Media::read();
        let playing = media.playing();
        let title = String::from(media.title());
        let artist = String::from(media.artist());
        let art_url = String::from(media.art_url());
        drop(media);

        if playing && !self.playing {
            let body = match (title.is_empty(), artist.is_empty()) {
                (true, _) => String::from("Playing"),
                (false, true) => title,
                (false, false) => format!("{title} — {artist}"),
            };

            self.show(
                Kind::Media,
                "Now Playing",
                &body,
                None,
                art_path(&art_url).as_deref(),
            );
        }

        self.playing = playing;

        false
    }
}

impl Osd {
    fn show(&self, kind: Kind, summary: &str, body: &str, value: Option<u8>, art: Option<&str>) {
        let value = value
            .map(|value| format!(" -h int:value:{value}"))
            .unwrap_or_default();
        let icon = art
            .map(|path| format!(" -i {}", quote(path)))
            .unwrap_or_default();

        amane::spawn(&format!(
            "notify-send -u low -a osd -t 2000 -h string:x-dunst-stack-tag:{}{value}{icon} {} {}",
            kind.tag(),
            quote(summary),
            quote(body),
        ));
    }
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn art_path(url: &str) -> Option<String> {
    let url = url
        .strip_prefix("file://localhost")
        .or_else(|| url.strip_prefix("file://"))
        .unwrap_or(url);

    if url.is_empty() || url.starts_with("http://") || url.starts_with("https://") {
        return None;
    }

    Some(percent_decode(url))
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%'
            && let Some(hex) = text.get(index + 1..index + 3)
            && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            decoded.push(byte);
            index += 3;
            continue;
        }

        decoded.push(bytes[index]);
        index += 1;
    }

    String::from_utf8_lossy(&decoded).into_owned()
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
