{...}: {
  flake.nixosModules.desktop-utils = {pkgs, ...}: {
    environment.systemPackages = with pkgs; [
      perlPackages.ImageExifTool
      mpv
      zathura
      libnotify
      brightnessctl
      playerctl
      localsend
      newsflash
      obsidian
      stremio-linux-shell
      tutanota-desktop
      foliate
    ];
    programs.obs-studio = {
      enable = true;
      enableVirtualCamera = true;
    };
    services = {
      upower.enable = true;
      power-profiles-daemon.enable = true;
      udev.packages = [pkgs.brightnessctl];
    };
  };
}
