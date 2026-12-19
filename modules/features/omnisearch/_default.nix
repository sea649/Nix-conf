{inputs, ...}: {
  perSystem = {pkgs, ...}: {
    packages.omnisearch =
      inputs.omnisearch.packages.${pkgs.stdenv.hostPlatform.system}.default;
  };

  flake.nixosModules.omnisearch = _: {
    imports = [inputs.omnisearch.nixosModules.default];

    services.omnisearch = {
      enable = true;
      configFile = ./config.ini;
    };
  };
}
