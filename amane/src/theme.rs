#![allow(dead_code)]

use std::sync::LazyLock;

// -- Bar theme --
// _  = 100% opacity (no alpha suffix)
// FF = 100% opacity
// E6 = 90% opacity
// CC = 80% opacity
// B3 = 70% opacity
// 99 = 60% opacity
// 80 = 50% opacity
// 66 = 40% opacity
// 4D = 30% opacity
// 33 = 20% opacity
// 1A = 10% opacity
// 00 = 0% opacity
pub const BAR: &str = "#1e1e2e99";
pub const SURFACE_0_TRANSPARENT: &str = "#31324499";
pub const NOTIFICATION_BACKGROUND: &str = "#313244E6";

// -- Wallpaper --
pub static WALLPAPER: LazyLock<String> = LazyLock::new(|| {
    std::env::var("AMANE_WALLPAPER")
        .unwrap_or_else(|_| "/home/sea/wallpaper/wallhaven-je8p85_1920x1200.png".to_owned())
});

// -- Font config --
pub const FONT: &str = "Maple Mono NF ExtraBold";

// -- Lock screen --

pub const LOCK_WALLPAPER: &str = "/home/sea/wallpaper/wallhaven-x6x3gz_1920x1200.png";
pub const LOCK_WALLPAPER_OVERLAY: &str =
    "/home/sea/Nix-conf/modules/features/desktop/hyprlock/cat.png";
pub const PROFILE: &str = "/home/sea/Nix-conf/assets/avatar.png";

// -- Color scheme
pub const ROSEWATER: &str = "#f5e0dc";
pub const FLAMINGO: &str = "#f2cdcd";
pub const PINK: &str = "#f5c2e7";
pub const MAUVE: &str = "#cba6f7";
pub const RED: &str = "#f38ba8";
pub const MAROON: &str = "#eba0ac";
pub const PEACH: &str = "#fab387";
pub const YELLOW: &str = "#f9e2af";
pub const GREEN: &str = "#a6e3a1";
pub const TEAL: &str = "#94e2d5";
pub const SKY: &str = "#89dceb";
pub const SAPPHIRE: &str = "#74c7ec";
pub const BLUE: &str = "#89b4fa";
pub const LAVENDER: &str = "#b4befe";
pub const TEXT: &str = "#cdd6f4";
pub const SUBTEXT_1: &str = "#bac2de";
pub const SUBTEXT_0: &str = "#a6adc8";
pub const OVERLAY_2: &str = "#9399b2";
pub const OVERLAY_1: &str = "#7f849c";
pub const OVERLAY_0: &str = "#6c7086";
pub const SURFACE_2: &str = "#585b70";
pub const SURFACE_1: &str = "#45475a";
pub const SURFACE_0: &str = "#313244";
pub const BASE: &str = "#1e1e2e";
pub const MANTLE: &str = "#181825";
pub const CRUST: &str = "#11111b";
