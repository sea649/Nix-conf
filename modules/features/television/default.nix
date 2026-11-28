{
  inputs,
  moduleWithSystem,
  ...
}: {
  flake.nixosModules.television = moduleWithSystem (
    {self', ...}: {
      environment.systemPackages = [self'.packages.television];
    }
  );

  perSystem = {
    pkgs,
    inputs',
    ...
  }: let
    configDir = pkgs.linkFarm "television-config" [
      {
        name = "config.toml";
        path = ./config.toml;
      }
      {
        name = "cable";
        path = ./cable;
      }
    ];
  in {
    packages.television = inputs.wrappers.lib.wrapPackage ({...}: {
      inherit pkgs;
      package = inputs'.television.packages.default;
      env.TELEVISION_CONFIG = "${configDir}";
    });
  };
}
