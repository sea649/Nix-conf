{self, ...}: {
  flake.nixosModules.desktop = _: let
    modules = with self.nixosModules; [
      # -- desktop environment --
      greeter
      otter-launcher
      polkit-agent
      screenshot
      amane
      nightlight
      dunst
      umbriel

      # -- Apps --
      browser
      keepassxc
      foot
      mullvad
      opencode
      qbittorrent
      nicotine-plus
      luciole

      # -- Utils --
      beets
      desktop-utils
      fsel
      gtk
      qt
      xkg
      xsettingsd
      devenv
    ];
  in {
    imports = modules;
  };
}
