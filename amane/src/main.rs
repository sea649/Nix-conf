mod bar;
mod lock;
mod osd;
mod theme;
mod wallpaper;

use amane::*;

fn main() {
    osd::start();

    App::new()
        .font(theme::FONT)
        .window_per_monitor(bar::view)
        .window_per_monitor(wallpaper::view)
        .lock(lock::view)
        .ipc("lock", |_| {
            Lock::start();
            String::from("locked")
        })
        .run();
}
