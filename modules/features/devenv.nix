_: {
  flake.nixosModules.devenv = _: {
    programs.devenv = {
      enable = true;
      enableZshIntegration = true;
    };
  };
}
