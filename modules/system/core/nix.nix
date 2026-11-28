{inputs, ...}: {
  flake.nixosModules.nix = {
    pkgs,
    config,
    ...
  }: {
    disabledModules = ["programs/tack.nix"];

    imports = [
      inputs.nix-index-database.nixosModules.nix-index
      inputs.tack.nixosModules.default
    ];
    # nix.package = pkgs.lix;
    nix.settings = {
      experimental-features = [
        "nix-command"
        "flakes"
      ];
      max-jobs = "auto";
      cores = 0;
      auto-optimise-store = true;
      build-dir = "/nix/tmp";
      extra-substituters = [
        "https://noctalia.cachix.org"
        "https://feel-co.cachix.org"
        "https://cache.manic.systems"
      ];
      extra-trusted-public-keys = [
        "noctalia.cachix.org-1:pCOR47nnMEo5thcxNDtzWpOxNFQsBRglJzxWPp3dkU4="
        "feel-co.cachix.org-1:nwEFNnwZvtl4KKSH5LDg+/+K7bV0vcs6faMHAJ6xx0w="
        "cache.manic.systems-1:s6OZanN8Us8vRi0jVivP3qlMn0cYHBjBALKrNe5nH8s="
      ];
    };
    nix.extraOptions = ''
      !include /run/agenix/nix-access-tokens
    '';
    programs.tack.enable = true;
    systemd.tmpfiles.rules = ["d /nix/tmp 0755 root root -"];
    programs.nh = {
      enable = true;
      flake = config.dotfiles.repoPath;
      clean = {
        enable = true;
        dates = "weekly";
        extraArgs = "--keep 5 --keep-since 3d";
      };
    };
    nixpkgs.config.allowUnfree = true;
    programs.nix-index-database.comma.enable = true;
  };
}
