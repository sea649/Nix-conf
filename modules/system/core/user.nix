_: {
  flake.nixosModules.user = {
    config,
    lib,
    ...
  }: {
    users.users.${config.dotfiles.username} = {
      isNormalUser = true;
      initialPassword = lib.mkIf (!config.dotfiles.impermanence.enable) "password";
      extraGroups = [
        "networkmanager"
        "wheel"
        "audio"
        "video"
      ];
    };
  };
}
