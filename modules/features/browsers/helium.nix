{inputs, ...}: {
  flake.nixosModules.helium = _: {
    imports = [inputs.helium.nixosModules.default];
    programs.helium.enable = true;
  };
}
