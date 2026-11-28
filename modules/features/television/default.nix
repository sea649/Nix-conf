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

  perSystem = {pkgs, ...}: let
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
      package = pkgs.television;
      env.TELEVISION_CONFIG = "${configDir}";
    });
  };
}
