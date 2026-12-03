{inputs, ...}: {
  flake.nixosModules.amane = {config, ...}: {
    environment.systemPackages = [inputs.amane.packages.x86_64-linux.default];
    environment.sessionVariables.AMANE_WALLPAPER = "${inputs.wallpapers}/${config.dotfiles.wallpaper}";
  };
}
