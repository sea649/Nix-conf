_: {
  flake.nixosModules.bootloader = {
    pkgs,
    config,
    ...
  }: {
    boot = {
      loader = {
        systemd-boot = {
          enable = true;
          configurationLimit = 10;
        };
        efi.canTouchEfiVariables = true;
      };

      kernelPackages =
        if config.dotfiles.kernel == "zen"
        then pkgs.linuxPackages_zen
        else if config.dotfiles.kernel == "jovian"
        then pkgs.jovianPackages.linuxPackages
        else pkgs.linuxPackages_latest;
    };
  };
}
