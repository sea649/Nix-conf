{self, ...}: {
  flake.nixosModules.desktop = {...}: let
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
      foliate
      keepassxc
      foot
      mullvad
      obs
      obsidian
      opencode
      qbittorrent
      nicotine-plus
      luciole
      tuta
      localsend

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
