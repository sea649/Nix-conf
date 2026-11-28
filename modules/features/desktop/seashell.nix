{
  inputs,
  ...
}: {
  flake.nixosModules.seashell = {pkgs, ...}: {
    imports = [inputs.seashell.nixosModules.default];

    programs.seashell = {
      enable = true;
      package = inputs.seashell.packages.${pkgs.stdenv.hostPlatform.system}.default;
    };
  };
}
