{...}: {
  flake.nixosModules.tuios = {
    config,
    pkgs,
    ...
  }: {
    environment.systemPackages = [pkgs.tuios];

    hjem.users.${config.dotfiles.username}.files = {
      ".config/tuios/config.toml".source = ./config.toml;
      ".config/tuios/nix-config.toml".source = ./nix-config.toml;
    };
  };
}
