mod bar;
mod lock;
mod notification;
mod osd;
mod theme;
mod wallpaper;

use amane::*;

fn main() {
    App::new()
        .font(theme::FONT)
        .window_per_monitor(bar::view)
        .window_per_monitor(notification::view)
        .window_per_monitor(wallpaper::view)
        .lock(lock::view)
        .ipc("lock", |_| {
            Lock::start();
            String::from("locked")
        })
        .ipc("notification-history", |_| notification::history_json())
        .run();
}
